//! Can one comb return every bolt to its hole? The arm must first take
//! the load off the joint. Drag here includes any remaining contact.

use std::f64::consts::{FRAC_PI_2, PI};

use super::*;

const HEIGHT: f64 = 2.0 * THICK as f64 * LAYER_HEIGHT;
const SECTION: f64 = HEIGHT * 2.0 * WIDTHS[1] as f64 * DIAMOND;
const AXIAL: f64 = DIAMOND_MODULUS * SECTION;
pub(super) const BENDING: f64 = AXIAL * HEIGHT * HEIGHT / 12.0;

/// Mean over the second repeat at 100.089 m/s, N. apm-md bolt slide
/// (2026), out/work/studies/mend/mechanics/full-two.txt.
pub const FAST: f64 = 6.058e-9;

// apm-md (2027), mend/release/head.txt. Means of successive 100 fs bins, N.
const SCAN: [f64; 13] = [
    -0.0741769437e-9,
    1.4283159239e-9,
    2.5092239815e-9,
    2.8972863983e-9,
    2.5663809235e-9,
    1.5749600235e-9,
    0.1290956461e-9,
    -1.5065923889e-9,
    -2.5629297745e-9,
    -3.0184998845e-9,
    -2.5645283502e-9,
    -1.5363416378e-9,
    -0.0210540867e-9,
];

/// Smaller of the two opposing peaks in N. Average the two sampling
/// intervals at ±0.631 Å in mend/release/head.txt (apm-md, 2027).
/// One 41-layer head at 325 K, with matching rows. The force reverses
/// on the way down the hill, so it is not a steady drag.
pub const ROW_FORCE: f64 = SCAN[3].min(-SCAN[9]);

/// Bending and shear stiffness at the foot of the neck, then stretch of
/// one rail pitch, N/m. Treat the head as a short bar loaded along its
/// length. Its axial stiffness is the last entry. Put all the resistance
/// at the bottom of the neck for the largest bending moment.
pub fn springs(bolt: Bolt, layers: f64) -> [f64; 4] {
    // Shear across perpendicular <110> directions, G = (C11 − C12)/2.
    // McSkimin & Andreatch (1972), https://www.ioffe.ru/SVA/NSM/Semicond/Diamond/mechanic.html
    // Parabolic shear stress on a rectangle gives 5/6 by integration
    // of stress squared. Cowper (1966), https://cir.nii.ac.jp/crid/1362825894360420096
    let shear = (1079e9 - 124e9) / 2.0;
    let length = layers * LAYER_HEIGHT;
    let depth = head((bolt.pitch / LAYER_HEIGHT).round() as usize) as f64 * LAYER_HEIGHT;
    let area = depth * 2.0 * WIDTHS[0] as f64 * DIAMOND;
    let moment = area * depth.powi(2) / 12.0;
    [
        3.0 * DIAMOND_MODULUS * moment / length.powi(3),
        (5.0 / 6.0) * shear * area / length,
        AXIAL / bolt.pitch,
        AXIAL / depth,
    ]
}

/// Free length in layers, between the bar and the head.
pub const NECK: f64 = (2 * (TALL - 2 * THICK)) as f64;

/// Direct pull on one fork in N. Load one pair of the ridge. Check
/// bearing and bending at the root of the offset shank (P/A + Pe/Z).
/// Uses the frame design stress. Surface flaws can lower it.
pub fn hook() -> f64 {
    let pair = 2.0 * LAYER_HEIGHT;
    let width = 2.0 * WIDTHS[0] as f64 * DIAMOND;
    let t = SHANK as f64 * pair;
    let eccentricity = (t + pair) / 2.0;
    let effective = t / (1.0 + 6.0 * eccentricity / t);
    MaterialId::Frame.get().strength * width * pair.min(effective)
}

/// Two pins bear on the shoulders left clear by the fork. Each extends
/// from the roof. Moment arm to the middle of the ridge, section bt²/6.
pub fn catch() -> f64 {
    let reach = ((BEHIND - THICK) as f64 / 2.0 + ROOF as f64 - 0.5) * 2.0 * LAYER_HEIGHT;
    let width = 2.0 * PIN_ROWS as f64 * DIAMOND;
    let t = PIN_LAYERS as f64 * LAYER_HEIGHT;
    MaterialId::Frame.get().strength * width * (t * t / (6.0 * reach)).min(2.0 * LAYER_HEIGHT)
}

// Neck height in mend/release/head.rs, apm-md (2027).
const CLAMP: f64 = 44.0;

/// The measured force includes flexure up to the clamp at layer 44.
/// Add only the extra displacement of the longer neck. Side contact
/// nearer the clamp has a shorter lever arm. Test that case separately.
pub fn extra_spring(bolt: Bolt, contact: f64) -> f64 {
    let compliance = |layers| {
        let [bend, shear, _, _] = springs(bolt, layers - contact);
        bend.recip() + shear.recip()
    };
    (compliance(NECK) - compliance(CLAMP)).recip()
}

/// Assumed room to either wall after allowing for the surface atoms.
pub const PLAY: f64 = DIAMOND / 2.0;

/// Half the full gap at a ridge, before allowing for surface atoms.
pub const BARE_PLAY: f64 = (BEHIND - THICK + ROOF - 1) as f64 * LAYER_HEIGHT;

/// Wall friction sensitivity, independent of the initial drag. Kajita
/// et al. (2023), doi:10.1021/acs.jctc.3c00295, table 1 and discussion.
/// Fully capped simulation at 51 m/s, diamond tip measurement, upper
/// end in air. None is a measurement on a slow rail in vacuum.
pub const FRICTION: [f64; 3] = [0.03, 0.05, 0.10];

/// Direct bond breaking on diamond (111). One outward bond per triangular
/// cell of side a/√2. Each atom shares four bonds. Divide atomisation heat
/// by two for a mean bond energy. Cox, Wagman & Medvedev (1984),
/// https://webbook.nist.gov/cgi/cbook.cgi?ID=C7440440&Mask=1
/// `matched` counts sites across the whole seam, including voids.
pub(super) fn weld(matched: f64) -> Faces {
    let sites = 4.0 / (3.0_f64.sqrt() * DIAMOND.powi(2));
    let bond = (716.68e3 - crate::carbon::DIAMOND) / (2.0 * crate::units::N_A);
    Faces { energy: matched * sites * bond, strength: matched * BREAKS }
}

/// Two estimates of drag in Pa for a smooth bearing, at speed v in m/s.
/// Drexler (1992), Nanosystems §10.4.6, summary for a 2 nm sleeve.
/// https://nanosystems.contact.ms/mobile_interfaces_and_moving_parts/
/// Divide power by speed and cylindrical area. Neither includes sticking.
pub fn bearing_shear(v: f64) -> [f64; 2] {
    let radius = 2e-9;
    let length = radius;
    [5.8e-16, 2.7e-14].map(|power_at_one| power_at_one * v / (2.0 * PI * radius * length))
}

/// One replaceable unit. Each outside face mates to the next group.
/// Inside, the blocks must stay together for the life of the unit.
#[derive(Debug)]
pub struct Group {
    /// Blocks lost to one fault.
    pub blocks: usize,
    /// One shared joint per axis.
    pub panels: [Panel; 3],
    /// Minimum plate and rail stock.
    pub stock: Stock,
    /// Worst energy required after charging plate mass to the truss, J/m².
    pub need: f64,
    /// Mass of one spare at the full frame allowance, kg.
    pub spare: f64,
}

impl Group {
    /// Count a regular stack with n typical blocks along each edge.
    /// Credit no stiffness to the plates. Check both body materials.
    pub fn new(factory: &Factory, n: usize) -> Self {
        assert!(n > 0);
        let size = crate::store::Gate::of(factory).block.map(|side| n as f64 * side);
        let stock = Stock::for_block(size, LAYERS as usize);
        let panels = Panel::block(size, BOLT);
        let frame = MaterialId::Frame.get();
        let spare = frame.fill * frame.density * size.iter().product::<f64>();
        let mut need = 0.0_f64;
        for (kind, stress) in BODY {
            let solid = kind.get();
            let core = solid.lattice((solid.fill - stock.fill).max(0.0));
            need = need.max(edge_energy(stress, FLAW, core.modulus()));
        }
        Self { blocks: n.pow(3), panels, stock, need, spare }
    }

    /// Energy margin on the outer joints alone. No credit for a bond inside.
    pub fn margin(&self) -> f64 {
        self.panels.iter().map(|p| p.shut().energy.min(HOLLOW) / self.need).fold(f64::INFINITY, f64::min)
    }

    /// Share going back on the shelf if every block must pass and faults
    /// occur independently. Common damage can give a very different result.
    pub fn reuse(&self, pass: f64) -> f64 {
        pass.powf(self.blocks as f64)
    }
}

/// A planar wave between walls. With load P, k² = P/EI, t = kx, the
/// displacement in units of half-play r between contacts at ±u is
/// (t − sin(t)/cos(u))/(u − tan(u)). It solves EI y'''' + P y'' = 0
/// with zero slope at both walls. The jump in EI y''' gives wall force.
/// Per length this is c r P²/EI, c = 1/[u(u − tan u)]. Minimise bending
/// energy less work of compression, −c r² P²/(2 EI), over wave length.
fn half_wave() -> f64 {
    let (mut lo, mut hi) = (FRAC_PI_2, PI);
    for _ in 0..48 {
        let u = (lo + hi) / 2.0;
        if u - u.tan() - u * u.tan().powi(2) < 0.0 {
            lo = u;
        } else {
            hi = u;
        }
    }
    hi
}

/// A steady push with uniform drag. Assumes a long shallow wave in a
/// straight groove. Ends, rough spots, adhesion and rail splices need tests.
#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    /// Free buckling load divided by the straight push.
    pub straight: f64,
    /// Drag at which the push diverges divided by applied drag.
    pub lock_margin: f64,
    /// Force at the comb, N.
    pub force: f64,
    /// Sum of absolute wall reactions on one rail, N.
    pub wall: f64,
    /// Distance between wall contacts near the key, m. Infinite if straight.
    pub spacing: f64,
    /// Far end's lag behind the comb, m.
    pub lag: f64,
    /// Work at constant resistance for half a pitch, J.
    pub work: f64,
    /// Time at the mean speed, s.
    pub seconds: f64,
}

impl Panel {
    /// Allowed lag, m, at the tightest exit with no placement error.
    pub fn clearance(self) -> f64 {
        let layers = (self.bolt.pitch / LAYER_HEIGHT).round() as usize;
        0.5 * self.bolt.pitch - (head(layers) + OFFSET) as f64 * LAYER_HEIGHT
    }

    /// Drag available per head on closing, N. A stronger grip still has
    /// to stretch the rail by less than the space at the end of a hole.
    pub fn pull_limit(self) -> f64 {
        let n = self.heads as f64;
        if self.bolts() == 0.0 {
            return 0.0;
        }
        let stretch = 2.0 * AXIAL * self.clearance() / (n * n * self.bolt.pitch);
        let strength = SECTION * MaterialId::Frame.get().strength / n;
        (hook() / n).min(stretch).min(strength)
    }

    /// Largest uniform resistance in N/head for both strokes. The push
    /// must fit the finger's cross section and leave the far head in its
    /// hole. No allowance for a catch, initial bow or placement error.
    pub fn guided_limit(self, speed: f64, play: f64, mu: f64) -> f64 {
        let (mut low, mut high) = (0.0, self.pull_limit());
        if high == 0.0 {
            return 0.0;
        }
        let capacity = self.rails() as f64 * hook();
        for _ in 0..48 {
            let mid = 0.5 * (low + high);
            let push = self.push(mid, speed, play, mu);
            if push.force <= capacity && push.lag <= self.clearance() {
                low = mid;
            } else {
                high = mid;
            }
        }
        low
    }

    /// `drag` in N/head, `speed` in m/s, `play` to either wall in m.
    /// Mitchell (1986), doi:10.2118/13064-PA, gives the tube analogue
    /// (c = 1/4 for a helix). Here the broad bar bends about its weak axis.
    /// From the free end dP/dx = drag/pitch + μ c r P²/EI. Apply the
    /// long-wave estimate over the whole buckled rail, even near that end.
    pub fn push(self, drag: f64, speed: f64, play: f64, mu: f64) -> Stroke {
        assert!(self.bolts() > 0.0 && drag >= 0.0 && speed > 0.0 && play >= 0.0 && mu >= 0.0);
        let n = self.heads as f64;
        let length = n * self.bolt.pitch;
        let load = n * drag;
        let straight = self.bolt.drag_limit(n) / drag;
        let u = half_wave();
        let wall_factor = play / (BENDING * u * (u - u.tan()));
        let angle = (mu * wall_factor * load * length).sqrt();
        let lock_margin = (FRAC_PI_2 / angle).powi(2);
        let buckled = straight < 1.0 && play > 0.0;
        // Mean load divided by the straight end load, and mean squared
        // load in the same units. Series keep both finite near zero.
        let (mean, square) = if !buckled {
            (0.5, 0.0)
        } else if angle >= FRAC_PI_2 {
            (f64::INFINITY, f64::INFINITY)
        } else if angle < 1e-3 {
            (0.5 + angle.powi(2) / 12.0, 1.0 / 3.0 + 2.0 * angle.powi(2) / 15.0)
        } else {
            (-angle.cos().ln() / angle.powi(2), (angle.tan() / angle - 1.0) / angle.powi(2))
        };
        let wall = square * wall_factor * load.powi(2) * length;
        let end = load + mu * wall;
        let force = self.rails() as f64 * end;
        let spacing = if buckled { 2.0 * u * (BENDING / end).sqrt() } else { f64::INFINITY };
        // Axial strain plus geometric shortening from the wave energy.
        let strain = AXIAL.recip() + if buckled { play * wall_factor } else { 0.0 };
        let lag = mean * load * length * strain;
        let travel = 0.5 * self.bolt.pitch;
        Stroke { straight, lock_margin, force, wall, spacing, lag, work: force * travel, seconds: travel / speed }
    }
}

/// Measured mean forces in N, apm-md (2027), mend/release/head.txt.
/// Average both visits to the same place. For a periodic potential
/// discard the small mean and fit the first three harmonics.
fn harmonics() -> [[f64; 2]; 3] {
    std::array::from_fn(|i| {
        let mut pair = [0.0; 2];
        let half = (SCAN.len() - 1) as f64 / 2.0;
        for (j, &force) in SCAN.iter().enumerate() {
            let weight = if j == 0 || j == SCAN.len() - 1 { 0.5 } else { 1.0 };
            let (s, c) = (PI * ((i + 1) * j) as f64 / half).sin_cos();
            pair[0] += weight * force * s / half;
            pair[1] += weight * force * c / half;
        }
        pair
    })
}

/// Energy, force and slope at one head. The y axis is along the rail.
/// The minimum of the leading sine is close to the first scan position.
fn row(curve: &[[f64; 2]; 3], y: f64) -> [f64; 3] {
    let k = PI / LAYER_HEIGHT;
    let (s, c) = (k * y).sin_cos();
    let (mut sn, mut cn) = (s, c);
    let mut sum = [0.0; 3];
    for (i, &[a, b]) in curve.iter().enumerate() {
        let q = (i + 1) as f64 * k;
        let d = a * cn - b * sn;
        sum[0] -= d / q;
        sum[1] += a * sn + b * cn;
        sum[2] += d * q;
        (sn, cn) = (sn * c + cn * s, cn * c - sn * s);
    }
    sum
}

/// One stroke of an end-driven elastic chain under continuous lips.
/// A stress test. The scan does not measure the force at a hole.
#[derive(Debug, Default)]
pub struct Drive {
    /// Largest load opposing the key, N per rail.
    pub peak: f64,
    /// Net work at the key, J per rail.
    pub work: f64,
    /// Work less the change in stored energy, J per rail.
    pub heat: f64,
    /// Distance still to travel at the far head, m.
    pub lag: f64,
    /// Force needed to keep the key at the end of travel, N.
    pub hold: f64,
    /// Fraction of head length behind the lips at the end of travel.
    pub overlap: f64,
}

#[derive(Default, Clone, Copy)]
struct Site {
    rail: f64,
    head: f64,
    phase: f64,
}

struct Chain {
    sites: Vec<Site>,
    curve: [[f64; 2]; 3],
    neck: f64,
    bar: f64,
}

impl Chain {
    // Edge-driven Frenkel–Kontorova chain, Ma et al. (2015),
    // doi:10.1103/PhysRevLett.114.055501. Each head has its own spring.
    // Take small steps downhill to the next stable equilibrium. Eliminate
    // the head variables first, leaving a tridiagonal rail. Pin the first
    // rail node at the key. The last is free.
    fn settle(&mut self, key: f64) -> (f64, f64) {
        let (k, b) = (self.neck, self.bar);
        let n = self.sites.len();
        self.sites[0].rail = key;
        let mut factors = vec![[0.0; 4]; n];
        let mut shift = 0.0_f64;
        for _ in 0..10000 {
            let (mut energy, mut reaction) = (0.0, 0.0);
            let mut residual = 0.0_f64;
            let mut prev = [0.0; 2];
            let mut positive = true;
            for (i, a) in self.sites.iter().enumerate() {
                let [u, f, slope] = row(&self.curve, a.head + a.phase);
                let stretch = a.rail - a.head;
                let back = a.rail - self.sites[i.saturating_sub(1)].rail;
                let front = a.rail - self.sites[(i + 1).min(n - 1)].rail;
                energy += u + 0.5 * (k * stretch * stretch + b * back * back);
                let h = k * stretch - f;
                let r = -k * stretch - b * (back + front);
                if i == 0 {
                    reaction = -r;
                } else {
                    residual = residual.max(r.abs());
                }
                residual = residual.max(h.abs());
                let p = k + slope + shift;
                let d = k + shift + b * if i + 1 == n { 1.0 } else { 2.0 } - k * k / p - b * prev[0];
                if p <= 0.0 || (i > 0 && d <= 0.0) {
                    positive = false;
                    break;
                }
                if i > 0 {
                    prev = [b / d, (r + k * h / p + b * prev[1]) / d];
                }
                factors[i] = [prev[0], prev[1], k / p, h / p];
            }
            if !positive {
                // A head at a crest can have negative stiffness. Add
                // damping until the Newton step points downhill.
                shift = (2.0 * shift).max(1.0);
                continue;
            }
            if residual < 1e-15 && shift == 0.0 {
                return (reaction, energy);
            }
            let (mut next, mut max) = (0.0, 0.0_f64);
            for [c, r, g, h] in factors.iter_mut().rev() {
                next = *r + *c * next;
                *r = next;
                *h += *g * next;
                max = max.max(next.abs()).max(h.abs());
            }
            let scale = (LAYER_HEIGHT / (8.0 * max)).min(1.0);
            for (a, &[_, r, _, h]) in self.sites.iter_mut().zip(&factors) {
                a.rail += scale * r;
                a.head += scale * h;
            }
            shift = 0.0;
        }
        panic!("rail did not settle at {key}");
    }
}

impl Panel {
    /// Push and pull from separately seated ends. One phase is the control. Scale
    /// contact by length for the short film heads, as in the pull test.
    /// The scan already includes local head deformation. Give the first
    /// bolt a favourable start near a minimum (bin zero). The phase of
    /// a real splice is unknown. Contact height is in layers above the head.
    pub fn strokes(self, phases: usize, contact: f64, steps_per_repeat: usize) -> [Drive; 2] {
        assert!(self.heads > 0 && steps_per_repeat > 0 && phases > 0 && (0.0..CLAMP).contains(&contact));
        let layers = (self.bolt.pitch / LAYER_HEIGHT).round() as usize;
        let ratio = head(layers) as f64 / head(LAYERS as usize) as f64;
        let mut chain = Chain {
            sites: (0..self.heads)
                .map(|i| Site {
                    phase: if phases == 2 {
                        advance(i) as f64 * LAYER_HEIGHT
                    } else {
                        2.0 * LAYER_HEIGHT * (i % phases) as f64 / phases as f64
                    },
                    ..Site::default()
                })
                .collect(),
            curve: harmonics().map(|pair| pair.map(|x| x * ratio)),
            neck: extra_spring(self.bolt, contact),
            bar: AXIAL / self.bolt.pitch,
        };
        let travel = self.bolt.pitch / 2.0;
        let steps = layers * steps_per_repeat / 4;
        [1.0, -1.0].map(|sign| {
            let origin = if sign > 0.0 { 0.0 } else { travel };
            for a in &mut chain.sites {
                a.head = origin;
                a.rail = origin;
            }
            let (mut force, mut energy) = chain.settle(origin);
            let start = energy;
            let dx = sign * travel / steps as f64;
            let mut stroke = Drive::default();
            for j in 1..=steps {
                let x = origin + dx * j as f64;
                let last = force;
                (force, energy) = chain.settle(x);
                stroke.peak = stroke.peak.max(sign * force);
                stroke.work += 0.5 * (last + force) * dx;
                stroke.lag = sign * (x - chain.sites.last().unwrap().head);
            }
            // Compare the final positions to the actual holes. A stuck
            // head can still be under its own lip, or reach the next.
            let length = head(layers) as f64 * LAYER_HEIGHT;
            let covered = |(i, site): (usize, &Site)| {
                let under = |start: f64| {
                    let end = start + length + OFFSET as f64 * LAYER_HEIGHT;
                    ((site.head + length).min(end) - site.head.max(start)).max(0.0)
                };
                let mut total = under(-site.phase);
                if let Some(next) = chain.sites.get(i + 1) {
                    total += under(self.bolt.pitch - next.phase);
                }
                total
            };
            stroke.overlap =
                chain.sites.iter().enumerate().map(covered).sum::<f64>() / (length * self.heads as f64);
            stroke.hold = force;
            stroke.heat = stroke.work - (energy - start);
            stroke
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_layer_cancels_only_the_odd_harmonics() {
        let curve = harmonics();
        let [a, b] = curve[0];
        let slope = a.hypot(b) * PI / LAYER_HEIGHT;
        let [bend, shear, rail, head] = springs(BOLT, NECK);
        println!(
            "harmonics {curve:?}, slope {slope}, full {:?} short {:?}",
            springs(BOLT, NECK),
            springs(FILMED, NECK)
        );
        assert!(rail > slope && head > slope && shear > slope && bend < slope);
        let mut peak = 0.0_f64;
        for i in 0..120 {
            let x = i as f64 * LAYER_HEIGHT / 60.0;
            let [_, f, _] = row(&curve, x);
            let delta = LAYER_HEIGHT * 1e-5;
            let difference = (row(&curve, x + delta)[0] - row(&curve, x - delta)[0]) / (2.0 * delta);
            assert!((difference - f).abs() < ROW_FORCE * 1e-8);
            peak = peak.max((f + row(&curve, x + LAYER_HEIGHT)[1]).abs() / 2.0);
        }
        let [a, b] = curve[1];
        assert!((peak / a.hypot(b) - 1.0).abs() < 0.002);
    }

    #[test]
    fn the_load_at_the_key_balances_all_the_heads() {
        let mut chain = Chain {
            sites: (0..12).map(|i| Site { phase: advance(i) as f64 * LAYER_HEIGHT, ..Site::default() }).collect(),
            curve: harmonics(),
            neck: extra_spring(BOLT, 0.0),
            bar: AXIAL / BOLT.pitch,
        };
        for i in 0..80 {
            let (load, _) = chain.settle(i as f64 * LAYER_HEIGHT / 10.0);
            let direct = chain.sites.iter().map(|s| row(&chain.curve, s.head + s.phase)[1]).sum::<f64>();
            assert!((load - direct).abs() < 3e-14);
        }
        chain.curve = [[0.0; 2]; 3];
        let (load, stored) = chain.settle(0.0);
        assert!(load.abs() < 1e-14 && stored < EV * 1e-8);
    }

    #[test]
    fn the_pins_can_take_the_local_load_if_the_heads_seat() {
        // Staggered pairs at 300 and 350 K. Mean holding forces in nN
        // at positions 3..=6 of apm-md (2027), mend/stagger/film.txt.
        // Use the finite lips only within the measured part of the stroke.
        let pairs = Panel::block(COMPUTER, FILMED)[1].heads / 2;
        let step = 2.0 * LAYER_HEIGHT / 8.0;
        let spring = AXIAL / (2.0 * FILMED.pitch);
        for f in [
            [-0.40468279, -0.31907458, -0.11869697, 0.08007496],
            [-0.45790889, -0.45006884, -0.15810522, 0.01960061],
        ] {
            // Start at the free end. Each pair adds to the tension in
            // the next span. Find the far displacement that puts the
            // first pair at zero. No extra neck spring in this scan.
            let (mut low, mut high) = (0.0, 2.5 * step);
            let (mut load, mut x) = (0.0, 0.0);
            for _ in 0..52 {
                let end = (low + high) / 2.0;
                x = end;
                load = 0.0;
                for _ in 0..pairs {
                    x -= load / spring;
                    let bin = (x / step + 0.5).clamp(0.0, 3.0);
                    let i = (bin as usize).min(2);
                    load -= 1e-9 * (f[i] + (f[i + 1] - f[i]) * (bin - i as f64));
                }
                if x > 0.0 {
                    high = end;
                } else {
                    low = end;
                }
            }
            println!("seated pairs: load {load} N, far end {high} m");
            let rigid = -0.5e-9 * (f[0] + f[1]) * pairs as f64;
            assert!(x.abs() < step * 1e-9 && load < rigid);
            assert!(load < hook() && load < catch() && rigid > catch());
        }
    }

    #[test]
    fn a_hook_must_move_the_last_head_too() {
        let film = Panel::block(COMPUTER, FILMED);
        let stock = Factory::stocked();
        let group = Group::new(&stock, stock.ratio.pow(2) as usize);
        println!("hook {} catch {}", hook(), catch());
        for face in [film[1], film[2], group.panels[2]] {
            let [push, pull] = face.strokes(2, 0.0, 24);
            println!("{} x {} push {push:?}, pull {pull:?}", face.rails(), face.heads);
            assert!(push.peak > hook() && push.lag > face.clearance() && push.overlap > 0.0);
            assert!(-pull.hold > catch());
            let need = if face.bolt == FILMED { required_energy() } else { group.need };
            assert!(face.covered(pull.overlap).energy < need && face.shut().energy > need);
            assert!(push.heat + pull.heat >= 0.0);
            let bound = harmonics().map(|[a, b]| a.hypot(b)).iter().sum::<f64>();
            assert!(push.peak <= face.heads as f64 * bound);
        }
    }

    #[test]
    fn the_speed_dependent_part_can_be_small_even_when_a_row_holds_fast() {
        let stock = Factory::stocked();
        let demo = Factory::demo();
        let group = Group::new(&stock, stock.ratio.pow(2) as usize);
        let rail = group.panels[2];
        let film = Panel::block(COMPUTER, FILMED)[1];
        let length = head(LAYERS as usize) as f64 * LAYER_HEIGHT;
        // Both neck sides and the two strips under the lips in the MD specimen.
        let area = 2.0 * length * (2.0 * LIP as f64 * LAYER_HEIGHT + (WIDTHS[1] - WIDTHS[2]) as f64 * DIAMOND);
        for factory in [stock, demo] {
            let period = factory.stage(factory.stages - 1).period;
            let v = BOLT.key_speed(period);
            let [low, high] = bearing_shear(v).map(|p| p * area);
            let linear = FAST * v / 100.089;
            println!("v {v} m/s, area {area} m², bearing {low} to {high} N, linear fast extrapolation {linear} N");
            assert!(high < rail.pull_limit() && high < ROW_FORCE);
            for mu in FRICTION {
                let s = rail.push(high, v, PLAY, mu);
                let limit = high * s.lock_margin;
                println!("mu {mu}, lock {limit} N/head, guided {s:?}");
                assert!(s.lock_margin > 1.0 && s.lag < rail.clearance());
                assert!(rail.push(linear, v, PLAY, mu).lag > rail.clearance());
                // Stress test with all the heads held at a peak at once.
                assert!(rail.push(ROW_FORCE, v, PLAY, mu).lock_margin < 1.0);
            }
            let key = film.push(FAST, FILMED.key_speed(period), PLAY, FRICTION[1]);
            println!("film fast load only {key:?}");
            assert!(key.lag > film.clearance());
        }
        let slow = BOLT.key_speed(stock.stage(stock.stages - 3).period);
        let threshold = rail.guided_limit(slow, PLAY, FRICTION[1]);
        let edge = rail.push(threshold, slow, PLAY, FRICTION[1]);
        println!("both strokes {threshold} N/head, at limit {edge:?}");
        assert!((edge.lag / rail.clearance() - 1.0).abs() < 1e-8);
        assert!(threshold > rail.limit() && threshold < rail.pull_limit());
        let tiny = rail.push(FAST / 1e6, slow, PLAY, FRICTION[1]);
        let finger = rail.grip() / rail.rails() as f64;
        let work = finger * LAYER_HEIGHT;
        println!(
            "one finger {finger} N, work to crest {} eV, free rail limit {}, in phase {} N",
            work / EV,
            rail.limit(),
            rail.key(ROW_FORCE)
        );
        println!(
            "at group pace, millionth {tiny:?}, pull {}, grip {}, clear {}",
            rail.pull_limit(),
            rail.grip(),
            rail.clearance()
        );
        assert!(tiny.straight < 1.0 && tiny.lag < rail.clearance());
        assert!(ROW_FORCE > finger);
    }

    #[test]
    fn other_locks_also_cost_space() {
        let factory = Factory::demo();
        let g = Group::new(&factory, factory.ratio.pow(2) as usize);
        let face = g.panels[2];
        let strength = MaterialId::Frame.get().strength;
        let ideal = Bolts.shut(1.0).energy;
        let plain = Faces::clean().energy;
        let coverage = (g.need - plain) / (ideal - plain);
        // Hook in place of an adhesive finger. Ignore bending. Give each
        // short rail one empty mill pitch for a key and its stroke.
        let hooked = (Panel::TIP * strength / ROW_FORCE).floor();
        let share = hooked / (1.0 + hooked);
        let radius = HEIGHT * DIAMOND_MODULUS / (2.0 * strength);
        let centres = BOLT.area / BOLT.pitch;
        let turn = (2.0 * WIDTHS[1] as f64 * DIAMOND).hypot(head(LAYERS as usize) as f64 * LAYER_HEIGHT);
        let run = face.heads as f64 * BOLT.pitch;
        // Half a nearest-neighbour spacing on (111), measured from one end.
        let max_twist = LAYER_HEIGHT / crate::store::Gate::of(&factory).block[0];
        let path = run / (0.5 * BOLT.pitch);
        let threaded = path * f64::from(factory.ratio);
        let wedge = PLAY / (0.5 * BOLT.pitch);
        println!(
            "dovetail {path} strokes, through rod {threaded}, wedge back-drives {:?}",
            FRICTION.map(|mu| mu < wedge)
        );
        println!(
            "minimum coverage {coverage}, hook {hooked} heads, return diameter {} vs centres {centres}, turning diameter {turn}, full run {run}, wedge slope {wedge}, needed bond share {}, angular tolerance {max_twist} rad",
            2.0 * radius,
            g.need / weld(1.0).energy
        );
        assert!(share < coverage && turn > centres && 2.0 * radius > centres);
        assert!(plain < g.need && g.need < weld(1.0).energy);
    }

    #[test]
    fn pulling_from_both_ends_needs_clear_paths() {
        // Reverse placement order. Test even the favourable case of
        // fingers reaching through empty cells with no space for a wrist.
        let mut occupied = [true; 27];
        let (mut one, mut both) = (0, 0);
        for task in crate::Schedule::stocked().tasks.iter().rev() {
            let i = task.cell;
            occupied[i] = false;
            for (normal, along) in [(1, 3), (3, 9), (9, 1)] {
                let neighbour = |step: usize, sign: isize| {
                    let at = i / step % 3;
                    (0..3).contains(&(at as isize + sign)) && occupied[i.wrapping_add_signed(sign * step as isize)]
                };
                for side in [-1, 1] {
                    if !neighbour(normal, side) {
                        continue;
                    }
                    let [a, b] = [-1, 1].map(|s| !neighbour(along, s) && !neighbour(along, 2 * s));
                    one += usize::from(a || b);
                    both += usize::from(a && b);
                }
            }
        }
        println!("single access {one}, double {both}");
        assert_eq!(one, 3 * 2 * 3 * 3);
        assert!(both < one);
    }

    #[test]
    fn pressure_on_the_walls_accounts_for_the_extra_push() {
        let face = Panel::block(COMPUTER, FILMED)[1];
        let mu = FRICTION[1];
        let speed = FILMED.key_speed(Factory::demo().stage(crate::factory::CAR_STAGES - 1).period);
        let trial = face.push(FAST, speed, PLAY, mu);
        let critical = FAST * trial.lock_margin;
        let f = critical / 2.0;
        let run = face.push(f, speed, PLAY, mu);
        // March the force balance down the rail, beginning at the free end.
        // Each contact changes the transverse shear by 2EI y'''.
        let u = half_wave();
        let ds = face.heads as f64 * FILMED.pitch / 10000.0;
        let mut p = 0.0_f64;
        let mut wall = 0.0;
        for _ in 0..10000 {
            let k = (p / BENDING).sqrt();
            let reaction = 2.0 * PLAY * BENDING * k.powi(3) / (u - u.tan());
            let normal = reaction * ds * k / (2.0 * u);
            wall += normal;
            p += f * ds / FILMED.pitch + mu * normal;
        }
        assert!((wall / run.wall - 1.0).abs() < 0.001);
        assert!((p * face.rails() as f64 / run.force - 1.0).abs() < 0.001);
        assert!((run.work / run.seconds - speed * run.force).abs() < 1e-12 * speed * run.force);
        assert!(face.push(critical * 1.01, speed, PLAY, mu).force.is_infinite());
        let free = face.push(f, speed, PLAY, 0.0);
        assert!((free.force / face.key(f) - 1.0).abs() < 1e-12);
        assert!(free.lag < run.lag && free.spacing > run.spacing);
        let light = face.push(face.limit() / 2.0, speed, PLAY, mu);
        assert!(light.straight > 1.0 && light.wall == 0.0 && light.lag < face.clearance());
        assert!((face.guided_limit(speed, 0.0, mu) / face.pull_limit() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn the_outer_plates_leave_less_diamond_for_the_core() {
        let factory = Factory::demo();
        let frame = MaterialId::Frame.get();
        let single = Group::new(&factory, 1);
        let mut fit = None;
        for n in 1..=factory.ratio.pow(2) as usize {
            let group = Group::new(&factory, n);
            let stock = group.stock;
            let kg = stock.kg.iter().sum::<f64>();
            let count = group.blocks as f64;
            let cuts = stock.each / count;
            let pass = crate::recycle::Recycler::default().reuse;
            let keep = group.reuse(pass);
            let max_fault = 1.0 - pass.powf(1.0 / count);
            println!(
                "reuse {keep}, target fault fraction {max_fault}, extra rail cycles {}",
                cuts / PIECES.powi(3)
            );
            assert!(keep <= pass && 1.0 - keep <= count * (1.0 - pass));
            let weakest = group.panels.map(|p| p.shut().energy).into_iter().fold(f64::INFINITY, f64::min);
            println!(
                "{n} across, {count} blocks, spare {} kg, plates {kg} kg, fill {}, {} sets per cut, {cuts} per block, {weakest} vs {} J/m²",
                group.spare, stock.fill, stock.each, group.need
            );
            assert!((group.spare / single.spare - count).abs() < 1e-9);
            assert_eq!(kg <= group.spare, group.need.is_finite());
            if kg <= group.spare {
                for (kind, stress) in BODY {
                    let material = kind.get();
                    let e = material.lattice(material.fill - stock.fill).modulus();
                    for p in group.panels {
                        assert_eq!(
                            p.shut().strength_with_edge_flaw(FLAW, e) >= stress,
                            p.shut().energy >= edge_energy(stress, FLAW, e)
                        );
                    }
                }
            }
            if group.margin() >= 1.0 {
                fit.get_or_insert(n);
                assert!(weld(frame.fill - stock.fill).energy < group.need);
            }
        }
        println!("first outer fit {fit:?}, ideal weld {:?}, mean plane {:?}", weld(1.0), weld(frame.fill));
        assert!(fit.is_some() && single.margin() < 1.0);
    }
}
