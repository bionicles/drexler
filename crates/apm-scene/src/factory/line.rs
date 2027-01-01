//! Each delivery brings three crossbeams, one over each row. A shoe on the beam
//! follows each piece sideways. The bottom beam folds into the walls first,
//! then the middle layer lands and its beam folds. The roof comes down last.
//! Times below are distances travelled by the centre, in room lengths.

use apm_core::{Method, line};
use apm_geom::{
    Aabb, Paint,
    machines::{DEPTH, DOCK, PORT, RISE, ROAD, STAND, TABLE, WALL},
    products::ENVELOPE,
};
use glam::{Affine3A, Vec2, Vec3};

use super::{Handling, Painter, Part, Place, RATIO, Work, home, is_real, maker, mills, slot, split, waiting};
use crate::{
    ease::{linstep, ramp},
    library::ProductKit,
};

// Start the squeeze once the last delivery is in. Each layer clears its beam
// while the next is still more than a beam thickness away.
const BARS: f32 = 0.002;
const SEAT: [f32; 3] = [0.008, 0.099, 0.191];
// The longest load has cleared the feeder deck by this point.
const CLEAR: f32 = 0.024;
const LIFT: f32 = 0.015;
const FOLD: f32 = 0.025;
const FACE: f32 = 0.60;
const RUNNER: f32 = 0.033;
const THICK: f32 = 0.013;
const DROP: f32 = 0.006;
const SPAN: f32 = DEPTH - 2.0 * WALL;
const PUSH: [f32; 2] = [SEAT[2], SEAT[2] + 0.05];

pub(super) fn center(phase: f32) -> f32 {
    line::center(f64::from(phase)) as f32
}

fn taken(i: usize) -> f32 {
    line::taken_over(RATIO - 1 - i) as f32
}

/// Start and stop in a quarter of the descent each. Integrating
/// v = 3u² − 2u³ on each end gives half a quarter of travel there,
/// so the steady speed in the middle is 4/3 of the mean.
fn descend(t: f32) -> f32 {
    let edge = t.min(1. - t);
    let u = (4. * edge).clamp(0., 1.);
    let moved = (0.25 * u.powi(3) * (1. - 0.5 * u) + (edge - 0.25).max(0.)) / 0.75;
    if t < 0.5 { moved } else { 1. - moved }
}

fn part(from: Vec3, home: Vec3, [column, row]: [usize; 2], phase: f32) -> Vec3 {
    let x = center(phase);
    let seat = home + Vec3::X * (x - STAND);
    // Initially the centres are a third of a pitch apart, whatever the cut.
    // Interpolate all gaps together, so even short pieces cannot overtake.
    let out = center(taken(0));
    let fed = from.x + x - center(taken(column));
    let along = fed + (seat.x - fed) * ramp(out, BARS, x);
    let down = if row == 0 {
        ramp(line::TAKEN_OVER as f32, RISE[1], along)
    } else {
        descend(linstep(CLEAR, SEAT[row], x))
    };
    Vec3::new(along, from.y + (seat.y - from.y) * down, from.z + (seat.z - from.z) * ramp(out, SEAT[0], x))
}

/// A single moulded shoe. Only the rims of the face touch. The centre can
/// move across the beam so that the highest point lies under the shoe.
fn shoe(part: &Part, crown: Vec3, at: Vec3, down: f32) -> Aabb {
    let half = part.half * Vec3::new(FACE, 0.0, FACE);
    let limit = part.half - half;
    let top = at.y + part.half.y + DROP;
    let reach = (part.half.y + DROP - crown.y) * down;
    let high = at + crown.clamp(-limit, limit);
    let high = high.with_y(top);
    Aabb { min: high - half - Vec3::Y * reach, max: high + half }
}

fn beam(at: Vec3, half: Vec3, side: f32, out: f32) -> Aabb {
    let wide = 0.5 * SPAN;
    let size = Vec3::new(half.x.min(RUNNER), 0.5 * THICK, 0.5 * wide * out);
    Aabb::centered(Vec3::new(at.x, at.y + half.y + DROP + size.y, side * (wide - size.z)), size)
}

/// The beam meets an arriving part at feeder speed. Its two halves close
/// before the shoe descends and open only when the shoe has risen clear.
fn reach(waited: f32, placed: f32) -> (f32, f32) {
    let travel = waited * line::PITCH as f32;
    let out = ramp(-LIFT - FOLD, -LIFT, travel) * (1. - ramp(LIFT, LIFT + FOLD, placed));
    let down = ramp(-LIFT, 0., travel) * (1. - ramp(0., LIFT, placed));
    (out, down)
}

/// The deck carries the furthest pad to the handoff. Its end lies
/// half a stock pitch beyond the centre of the last load.
pub(super) fn deck() -> Aabb {
    Aabb {
        min: Vec3::new(0.5, TABLE - 0.003, -0.5 * ENVELOPE.z),
        max: Vec3::new(super::EXIT_AT as f32 + 0.5 * super::QUEUE, TABLE, 0.5 * ENVELOPE.z),
    }
}

fn pushed(x: f32) -> f32 {
    ramp(PUSH[0], PUSH[1], x) * (1.0 - ramp(0.77, 0.82, x))
}

fn pusher_number(product: i64) -> u32 {
    product.rem_euclid(4) as u32
}

impl Painter<'_> {
    pub(super) fn line<'w>(
        &mut self,
        stage: i32,
        place: &Place,
        cycles: f64,
        work: &dyn Fn(i64) -> Work<'w>,
        width: f32,
        haze: f32,
    ) {
        let first = (cycles - 1.0).floor() as i64 + 1;
        let lead = f64::from(LIFT + FOLD) / line::PITCH;
        for product in first..=(cycles - line::FIRST_PART + lead).floor() as i64 {
            let phase = (cycles - product as f64) as f32;
            let job = work(product);
            if is_real(job) {
                self.flowing(stage, place, (job, pusher_number(product)), phase, width, haze);
            }
        }
    }

    fn flowing(
        &mut self,
        stage: i32,
        place: &Place,
        (work, number): (Work<'_>, u32),
        phase: f32,
        width: f32,
        haze: f32,
    ) {
        let cubes = self.cubes(stage, width, place.mirrored);
        let x = center(phase);
        let seen = width > self.eye.least.joints && width * THICK >= 1.0;
        if seen && pushed(x) > 0.0 {
            let rear = self.rear(work, place, width) + x - STAND;
            self.pusher(place, number, Vec2::X * rear, pushed(x), width, |part| part.haze(haze));
        }
        let mut beams = [false; RATIO * RATIO];
        let mut supported = [false; RATIO * RATIO];
        for cell in 0..RATIO.pow(3) {
            let [i, j, k] = split(cell);
            let waited = phase - taken(i);
            if waited * (line::PITCH as f32) < -LIFT - FOLD
                || (self.is_works && self.latches.lends(maker(place, cell)))
            {
                continue;
            }
            let Some(piece) = work.piece(cell, cubes, place.mirrored, Method::Line) else { continue };
            let home = home(&piece);
            let at = part(waiting(k + RATIO * j, &piece), home, [i, j], phase);
            let shift = at - home;
            let placed = x - SEAT[j];
            if seen {
                let kit = work.kit(cell, place.mirrored, Method::Line);
                if placed < LIFT + FOLD {
                    let [rod, pad] = self.kits.fixtures.press;
                    let draw = |bounds: Aabb| mills::span(bounds.min, bounds.max);
                    let (out, down) = reach(waited, placed);
                    let n = i + RATIO * j;
                    if !beams[n] {
                        beams[n] = true;
                        if out > 0.0 {
                            for side in [-1., 1.] {
                                let pose = draw(beam(at, piece.half, side, out));
                                self.out.draw(rod, place.instance(slot::ARMS + n as u32, pose).haze(haze));
                            }
                        }
                    }
                    if down > 0.0 {
                        let crown =
                            kit.map_or_else(|| piece.surface(1.), |kit| piece.home.transform_vector3(kit.crown));
                        let pose = draw(shoe(&piece, crown, at, down));
                        self.out.draw(pad, place.instance(slot::STANDS, pose).haze(haze));
                    }
                }
                if !matches!(work, Work::Cube { .. }) && !std::mem::replace(&mut supported[i + RATIO * k], true) {
                    let up =
                        ramp(-LIFT, 0., placed) * if stage == 0 { 1. - ramp(SEAT[2], PUSH[1], x) } else { 1. };
                    if up > 0. {
                        self.nest(place, &piece, kit, at, TABLE, up, haze);
                    }
                }
            }
            if waited < 0.0 {
                continue;
            }
            let light = |join: f32| linstep(-0.015, 0., x - join) * (1. - linstep(0., 0.025, x - join));
            let handling = Handling {
                shift,
                tipped: 0.,
                size: 1.,
                waited: waited * 0.3,
                placed,
                glow: 0.35 * light(BARS).max(light(SEAT[0])).max(light(SEAT[j])),
                bonded: if stage == 0 { ramp(0.25, 0.60, x) } else { 0. },
                locked: 1. - ramp(SEAT[2], PUSH[1], x),
            };
            self.part(stage, place, work, (cell, piece), handling, width, haze);
        }
    }

    /// A straight conveyor continues through the open sleeve. Keep each load
    /// opaque until even its trailing edge has left the view.
    pub(super) fn leaving<'w>(&mut self, place: &Place, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let end = super::DOCKED + 0.5 * DOCK;
        let half = 0.5 * ENVELOPE;
        // An end-on view looks down the length of the conveyor. Stop where
        // even a chamber would be below the detail limit.
        let [left, right] = self.eye.reach([-1., 1.].map(|side| place.at.z + side * PORT[1] * place.scale));
        let extent = if place.mirrored { place.at.x - left } else { right - place.at.x };
        let horizon = self.eye.height / (2. * self.eye.tan_half.y * self.eye.least.hull);
        let far = (extent / place.scale + ENVELOPE.x).clamp(ROAD, horizon.max(ROAD));
        let pose = mills::span(Vec3::new(end, TABLE - 0.016, -PORT[1]), Vec3::new(far, TABLE, PORT[1]));
        self.out.draw(self.kits.mill.slab, place.instance(slot::LEDGE, pose).paint(Paint::Slate));
        let oldest = (cycles - line::phase_at(f64::from(far + half.x))).ceil().max(0.) as i64;
        for product in oldest..cycles.floor() as i64 {
            let x = center((cycles - product as f64) as f32);
            let mid = place.point(Vec3::new(x, TABLE + half.y, 0.));
            if !self.eye.sees_shade_of_box(mid, half * place.scale) {
                continue;
            }
            let job = work(product);
            let gone = Vec3::X * (x - STAND);
            for cell in 0..RATIO.pow(3) {
                let Some(part) = job.piece(cell, self.kits.cubes[0], place.mirrored, Method::Line) else {
                    continue;
                };
                let pose = Affine3A::from_translation(ProductKit::STAND + gone) * part.home;
                part.draw(self.out, place.instance(slot::PARTS + cell as u32, pose).seams(0.));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Parts, clearance::gap_between_boxes, stands::pads};
    use super::*;
    use crate::library::{Cubes, tests::cut_products};
    use apm_geom::{
        Product,
        machines::{HEIGHT, PUSHER},
    };

    fn cells(work: Work<'_>) -> Vec<(usize, Part)> {
        (0..RATIO.pow(3))
            .filter_map(|cell| Some((cell, work.piece(cell, Cubes::NONE, false, Method::Line)?)))
            .collect()
    }

    fn at(cell: usize, p: &Part, phase: f32) -> Vec3 {
        let [i, j, k] = split(cell);
        part(waiting(k + RATIO * j, p), home(p), [i, j], phase)
    }

    /// Look straight at the sleeve. Once the front is out of frame, the
    /// back must keep moving at feed speed with all of its paint.
    #[test]
    fn loads_leave_the_dock_intact() {
        use super::super::{Eye, Factory, Moment, Site, ordered};
        use crate::{Camera, Frame};
        let library = crate::library::tests::outline();
        let car = &library.kits.products[0];
        let factory = Factory::new(Method::Line);
        let eye = Eye::new(&Camera::looking(Vec3::NEG_Z, 0.7, 1.), 1.6, 500., 1.);
        let work = ordered(car, 1);
        let moment = Moment {
            cycles: 1.,
            orders: 1,
            collected: 0,
            has_platform: true,
            time: 0.,
            stages: 2,
            zoom: 0.,
            site: Site::default(),
            eye: Vec3::new(super::super::DOCKED, 0., 1.),
            about: None,
            heat: 0.,
            blur: 0.,
            worn: None,
            way: factory.way(),
        };
        let place = moment.place(0);
        for step in 0..=20 {
            let cycles = 1. + f64::from(step) / 20.;
            let mut frame = Frame::default();
            let mut painter = Painter::new(&factory, &library.kits, car, &moment, eye, &mut frame);
            painter.leaving(&place, cycles, &work);
            let drawn: Vec<_> = frame.meshes.iter().flatten().filter(|p| p.scale() == 1.).collect();
            assert_eq!(drawn.len(), car.blocks.iter().flatten().count());
            let x = drawn.iter().map(|p| p.at().x).sum::<f32>() / drawn.len() as f32;
            assert!((x - place.at.x - center(cycles as f32)).abs() < 1e-5);
            for item in drawn {
                assert_eq!(bytemuck::bytes_of(item), bytemuck::bytes_of(&item.fade(0.)));
            }
        }
    }

    #[test]
    fn parts_start_at_the_hatch_and_end_up_in_the_product() {
        for kit in cut_products() {
            for (cell, p) in cells(Work::Product(kit)) {
                let [i, j, k] = split(cell);
                let from = waiting(k + RATIO * j, &p);
                assert!(at(cell, &p, taken(i)).distance(from) < 1e-6);
                assert!(at(cell, &p, 1.).distance(home(&p) + Vec3::X * (center(1.) - STAND)) < 1e-6);
            }
        }
    }

    /// Check the moving envelopes through a whole pitch, including the products
    /// on both sides. Only a shoe and its own part can share a cell.
    fn watch(work: Work<'_>, name: &str) {
        let parts = cells(work);
        let mut boxes = Vec::new();
        let rear = parts.iter().map(|(_, p)| p.center.x - p.half.x).reduce(f32::min).unwrap();
        let mut fastest = 0f32;
        for step in 0..1200 {
            let clock = step as f32 / 1200.;
            boxes.clear();
            for hatch in 0..RATIO * RATIO {
                let in_room = |p| super::super::feeder_center(hatch) + p / RATIO as f32;
                let ledge = Aabb { min: in_room(deck().min), max: in_room(deck().max) };
                if hatch < RATIO {
                    let slot = apm_geom::machines::tray_slot();
                    assert!(slot.distance(ledge.min) < 1e-6 && slot.distance(ledge.max) < 1e-6);
                }
                boxes.push((3, hatch, "deck", ledge));
            }
            for cycle in -1..=2 {
                let phase = clock + cycle as f32;
                let x = center(phase);
                if phase > 1. {
                    continue;
                }
                let mut beams = [false; 9];
                let mut stands = [false; 9];
                for &(cell, ref p) in &parts {
                    let [i, j, k] = split(cell);
                    let waited = phase - taken(i);
                    if waited * (line::PITCH as f32) < -LIFT - FOLD {
                        continue;
                    }
                    let pos = at(cell, p, phase);
                    let speed = pos.distance(at(cell, p, phase + 0.0005)) / (0.0005 * line::PITCH as f32);
                    fastest = fastest.max(speed);
                    let kit = work.kit(cell, false, Method::Line);
                    let placed = x - SEAT[j];
                    let mut add = |kind, bounds: Aabb| boxes.push((cycle, cell, kind, bounds));
                    add("part", Aabb::centered(pos, p.half));
                    let (out, down) = reach(waited, placed);
                    if down > 0. {
                        let top = kit.map_or(Vec3::Y * p.half.y, |kit| kit.crown);
                        let pad = shoe(p, top, pos, down);
                        if waited >= 0. && placed <= 0. {
                            let point = pos + top;
                            assert!(
                                (point.y - pad.min.y).abs() < 1e-6 && pad.distance(point) < 1e-5,
                                "{name} {cell} {point} {pad:?}"
                            );
                            assert!(gap_between_boxes(&pad, &beam(pos, p.half, point.z.signum(), 1.)) < 1e-6);
                        }
                        add("shoe", pad);
                    }
                    if placed < LIFT + FOLD && !std::mem::replace(&mut beams[i + 3 * j], true) {
                        for side in [-1., 1.] {
                            let rod = beam(pos, p.half, side, out);
                            assert!(
                                rod.max.y <= 0.5 * HEIGHT - WALL && rod.min.x >= -0.5 && rod.max.x <= 0.5,
                                "{name} {rod:?}"
                            );
                            add("beam", rod);
                        }
                    }
                    if !std::mem::replace(&mut stands[i + 3 * k], true) && placed > -LIFT {
                        pads(p, kit, pos, TABLE, ramp(-LIFT, 0., placed), |pad| add("seat", pad));
                    }
                }
                if pushed(x) > 0. {
                    let half = Vec3::new(0.5 * PUSHER.x, 0.5 * PUSHER.y * pushed(x), PUSHER.z);
                    boxes.push((
                        cycle,
                        27,
                        "pusher",
                        Aabb::centered(Vec3::new(x + rear - half.x, TABLE + half.y, 0.), half),
                    ));
                }
            }
            for (i, &(n, a, kind, one)) in boxes.iter().enumerate() {
                for &(m, b, other, two) in &boxes[..i] {
                    if (n, a) == (m, b) && other == "part" && matches!(kind, "seat" | "shoe") {
                        continue;
                    }
                    let gap = gap_between_boxes(&one, &two);
                    assert!(
                        gap >= -1e-5,
                        "{name} {clock}: {kind} {n}/{a} and {other} {m}/{b} overlap by {} {one:?} {two:?}",
                        -gap
                    );
                }
            }
        }
        println!("{name} peak speed {fastest:.2} times feed");
        assert!(fastest < 2.6);
    }

    #[test]
    fn parts_and_presses_never_run_into_each_other() {
        let mut low = Vec3::INFINITY;
        let mut high = Vec3::NEG_INFINITY;
        for kit in cut_products() {
            watch(Work::Product(kit), &kit.id);
            for block in kit.blocks.iter().flatten() {
                low = low.min(block.half);
                high = high.max(block.half);
            }
        }
        // A solid feeder with the shortest pieces must close the largest gaps.
        // The tallest pieces leave the least room for a beam.
        for half in [low, high, low.with_y(high.y), high.with_y(low.y)] {
            watch(Work::Cube { half, paint: Paint::Frame, parts: Parts::Alike }, "block");
        }
    }

    #[test]
    fn the_smallest_works_are_stiff_enough() {
        use apm_core::{
            beam::{Beam, Held, flat, sticks_beyond},
            joint::{DIAMOND_MODULUS, Faces},
        };
        let size = RATIO as f64 * f64::from(apm_geom::mill::BAY) * 1e-9;
        let metres = |u: f32| f64::from(u) * size;
        let modulus = DIAMOND_MODULUS;
        // The halves lock at the centre until the load is off.
        let rod = Beam {
            length: metres(SPAN),
            inertia: flat(metres(apm_geom::machines::WEB * 2. * RUNNER), metres(THICK)),
            modulus,
            held: Held::AtBothEnds,
        };
        assert!(rod.wobble() < 0.12e-9, "rods shake by {} m", rod.wobble());
        let free = sticks_beyond(Held::AtBothEnds, metres(2. * WALL), 1e-9, modulus, Faces::clean().energy);
        assert!(free > metres(HEIGHT - 2. * WALL));
    }

    /// Upper bound on acceleration. For s=10t³-15t⁴+6t⁵, max s'=15/8
    /// and max |s''|=10/√3 (solve s'''=0). The bottom follows y(x(t)).
    fn acceleration(cell: usize, p: &Part) -> f64 {
        let [i, j, k] = split(cell);
        let out = center(taken(0));
        let from = waiting(k + RATIO * j, p);
        let delta = (from - home(p) - Vec3::X * (center(taken(i)) - STAND)).abs().as_dvec3();
        let peak = 10. / 3f64.sqrt();
        let ax = peak * delta.x / f64::from(BARS - out).powi(2);
        let az = peak * delta.z / f64::from(SEAT[0] - out).powi(2);
        let ay = if j == 0 {
            let run = f64::from(RISE[1]) - line::TAKEN_OVER;
            let speed = 1. + 15. / 8. * delta.x / f64::from(BARS - out);
            delta.y * (peak * (speed / run).powi(2) + 15. / 8. * ax / run)
        } else {
            // The steepest slope of 3u² − 2u³ is 3/2 at u = 1/2.
            (4. / 3.) * 4. * 1.5 * delta.y / f64::from(SEAT[j] - CLEAR).powi(2)
        };
        ax.hypot(ay).hypot(az)
    }

    /// Integrate the cut solid in metres. A column with material below the
    /// shoe contributes to its fitted face once, however many skins it crosses.
    fn load_and_face(product: &Product, cell: usize, pad: Aabb) -> (f64, f64) {
        use apm_core::material::{MATERIALS, MaterialId};
        let bounds = product.grid.cell(glam::UVec3::from(split(cell).map(|x| x as u32)));
        let scale = product.scale();
        // Sample each axis twice as finely as the product material budget.
        let width = 0.5 * crate::library::volume_step(product);
        let count = (bounds.size() / width).ceil().as_uvec3();
        let step = bounds.size() / count.as_vec3();
        let mut mass = 0.;
        let mut seen = vec![false; (count.x * count.z) as usize];
        for solid in &product.solids {
            let area = solid.shape.bounds().intersect(bounds);
            if area.is_empty() {
                continue;
            }
            let low = ((area.min - bounds.min) / step).as_uvec3();
            let high = ((area.max - bounds.min) / step).ceil().as_uvec3().min(count);
            for i in low.x..high.x {
                for k in low.z..high.z {
                    for j in low.y..high.y {
                        let p = bounds.min + (glam::UVec3::new(i, j, k).as_vec3() + 0.5) * step;
                        if solid.shape.distance(p) >= 0. {
                            continue;
                        }
                        let m = MATERIALS.get(solid.paint_at(p) as usize).unwrap_or(MaterialId::Frame.get());
                        mass += m.lattice(m.fill).density();
                        let q = (p - bounds.center()) * scale;
                        if pad.distance(q.with_y(pad.center().y)) <= 0. {
                            seen[(k * count.x + i) as usize] = true;
                        }
                    }
                }
            }
        }
        let area = seen.into_iter().filter(|&b| b).count() as f64 * f64::from(step.x * step.z);
        (mass * step.as_dvec3().element_product(), area)
    }

    #[test]
    fn weight_and_acceleration_fit_the_grip() {
        use apm_core::{
            factory::REFERENCE_SPEED,
            strategy::grip::{GRIPS, NEEDED, Rims, Trial},
        };
        // CGPM (1901), Declaration 2, doi:10.59161/CGPM1901DECL2E.
        let gravity = 980.665 / 100.;
        for (kit, make) in cut_products().iter().zip(Product::catalogue()) {
            let product = make();
            let room = f64::from(kit.chamber);
            let mut heavy = (0., 0., 0., 0.);
            for (cell, p) in cells(Work::Product(kit)) {
                let pad = shoe(&p, kit.blocks[cell].as_ref().unwrap().crown, Vec3::ZERO, 1.);
                let (mass, area) = load_and_face(&product, cell, pad);
                let accel = acceleration(cell, &p) * REFERENCE_SPEED.powi(2) / room;
                let side = 2. * p.half.as_dvec3() * room;
                // The limits in grip.rs are per nominal square metre, including the empty space between rims.
                let pressure = |scale: f64| {
                    let width = side.x * scale * f64::from(FACE);
                    // Use the bolt grip if it fits, otherwise the passive rims.
                    GRIPS
                        .iter()
                        .filter(|g| g.depth() > 0. && g.depth() <= scale * side.y / 8.)
                        .map(|g| Trial::new(*g, width))
                        .chain([Trial::new(&Rims, width)])
                        .filter(|t| t.fits && t.leaves >= 2.)
                        .map(|t| t.holds * NEEDED)
                        .reduce(f64::max)
                        .expect("a grip that will let go")
                };
                let force = area * pressure(1.);
                let load = mass * (gravity + accel);
                if mass > heavy.0 {
                    heavy = (mass, accel, load, force);
                }
                assert!(force > load, "{} {cell}: {force} N against {load} N", kit.id);
                // A feeder closes 27 smaller gaps of its own. Bound the load
                // on a full block by filling it with the densest lattice.
                let cube = Work::Cube { half: p.half, paint: Paint::Frame, parts: Parts::Alike };
                let fastest = cells(cube).iter().map(|(cell, p)| acceleration(*cell, p)).fold(0., f64::max);
                let density =
                    apm_core::material::MATERIALS.iter().map(|m| m.lattice(m.fill).density()).fold(0., f64::max);
                // Per square metre, weight falls by three at each stage.
                // Inertia stays constant because acceleration triples.
                let inertial = fastest * REFERENCE_SPEED.powi(2) / room;
                let mut scale = 1. / RATIO as f64;
                while scale * room >= f64::from(apm_geom::mill::BAY) * 1e-9 {
                    let needed = density * side.y * (gravity * scale + inertial) / f64::from(FACE).powi(2);
                    assert!(pressure(scale) > needed, "{} {cell}, scale {scale}, {needed} Pa", kit.id);
                    scale /= RATIO as f64;
                }
            }
            let (mass, a, load, force) = heavy;
            println!("{} {mass:.6} kg {a:.2} m/s² {load:.4} N / {force:.2} N, {:.2}x", kit.id, force / load);
        }
        assert!(Trial::new(&Rims, f64::from(apm_geom::mill::BAY) * 1e-9).builds());
    }
}
