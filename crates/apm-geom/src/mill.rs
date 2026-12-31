//! Parts of the molecular mill, in nanometres.
//!
//! A mill is one long line behind a hatch of the last chamber. Raw gas comes in at the far end. Sorting rotors in three
//! bulkheads let through nothing but acetylene, which fills a duct along the whole mill. Under the duct, rollers bind
//! molecules in pockets and hand them to drums of tools, and the drums put them on blocks that a belt carries past.
//!
//! Carved shapes describe where atom *centres* may be, so gaps are wider than they look by about an atom's radius on
//! each side.

use std::f32::consts::TAU;

use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

use crate::{
    crystal::{Atom, DIAMOND},
    ease::ramp,
    mesh::Mesh,
    palette::Paint,
    shape::Shape,
};

/// Length of the bay that a mill's hatch belongs to: a chamber three stages into the works, of a factory for cars.
pub const BAY: f32 = 6.4e9 / 129_140_163.0;
/// Thickness of one layer of carbon atoms, as [110] faces grow: zigzag rows, each over a groove of the layer below.
pub const LAYER: f32 = DIAMOND * 0.353_553_4;
/// Layers in a finished block.
pub const LAYERS: usize = 88;

/// Tools around a drum. With fewer, it would be so thin that it bends when they pull.
pub const TIPS: usize = 9;
/// Pockets around a roller. It is smaller than a drum, because both have to fit under the ceiling.
pub const SITES: usize = 6;
/// Tools side by side on a drum, and their distance.
pub const ROWS: usize = 9;
/// From one row of tools to the next: six pairs of atoms in a row that runs across the belt.
pub const ROW: f32 = 6.0 * DIAMOND * 0.707_106_77;
/// Tools that pass while one block does, and the gap behind it.
pub const TIPS_PER_BLOCK: usize = 15;
/// From one tool to the next along the block: six rows of atoms.
pub const PITCH: f32 = 6.0 * DIAMOND;
/// Steps that a layer takes, a drum of tools for each: one for every pair of carbon atoms on a tile.
pub const STEPS: usize = 36;
/// Drums that close the two ends of a block along the belt, for every other layer: three at each, as one tool reaches three
/// places there.
pub const SIDES: usize = 6;
/// How far their tools lean over the block: 30 degrees. In the quantum trials, acetylene lost a hydrogen to the block if the
/// tool stood upright, and the tool did if it leaned by 60.
pub const LEAN: f32 = TAU / 12.0;
/// Radius at which the ends of a drum's tools move just as fast as the block.
pub const DRUM: f32 = TIPS as f32 * PITCH / std::f32::consts::TAU;
/// Radius at which a roller moves just as fast.
pub const ROLL: f32 = SITES as f32 * PITCH / std::f32::consts::TAU;
/// Distance of the centre of a bound molecule from the axis of its roller.
pub const POCKET: f32 = ROLL - 0.16;
/// Length of a tool, from where it is held to its outermost atom.
pub const TOOL: f32 = 1.13;

/// Takers around a wheel. They fetch hydrogens from what the tools have been given.
pub const TAKERS: usize = 6;
/// Radius at which the ends of takers move just as fast as the tools.
pub const TAKING: f32 = TAKERS as f32 * PITCH / std::f32::consts::TAU;
/// Radius of a wheel without its takers. They are short, so that it can be thick: heat would shake a thin one too much.
pub const HUB: f32 = 1.48;

/// Sorting rotor: radius of the ring that pocket centres sit on.
pub const ROTOR: f32 = 4.2;
/// Pockets around a sorting rotor.
pub const POCKETS: usize = 12;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Sorting rotor, axis along z: a solid wheel with binding pockets around its rim. It nearly touches the wall that it turns in:
/// spokes, or hollow faces, would let gas past it.
pub fn rotor() -> Vec<(Shape, Paint)> {
    let disc = Shape::rod(Vec3::Z, ROTOR + 0.05, 0.85, 0.12);
    let pocket = Shape::rod(Vec3::Z, 0.36, 2.0, 0.0).at(Vec3::X * (ROTOR + 0.03)).around(Vec3::Z, POCKETS);
    let hub = Shape::rod(Vec3::Z, 1.05, 0.95, 0.1);
    let bore = Shape::rod(Vec3::Z, 0.82, 3.0, 0.0);
    let wheel = disc.melt(hub, 0.1).minus(Shape::union([pocket, bore]));
    vec![(wheel, Paint::Coral)]
}

/// Fixed shaft that a sorting rotor turns on, with a cap that is wider than its bore.
pub fn axle() -> Vec<(Shape, Paint)> {
    let shaft = Shape::rod(Vec3::Z, 0.38, 1.75, 0.08);
    let cap = Shape::rod(Vec3::Z, 1.15, 0.22, 0.08).at(Vec3::Z * 1.59);
    vec![(Shape::union([shaft, cap]), Paint::Mustard)]
}

/// Where the rows of tools are, from the middle of a drum.
pub fn rows() -> impl Iterator<Item = f32> {
    (0..ROWS).map(|row| (row as f32 - 0.5 * (ROWS - 1) as f32) * ROW)
}

/// Needles that run over a row of tiles, one for every file of atoms along the belt, and how long they are.
pub const NEEDLES: usize = 12;
/// See above.
pub const NEEDLE: f32 = 1.5;

/// Where all needles behind a section stand, seen from the middle of the belt: along it, and across. Side by side, there would
/// be no room for them, so they stand in ranks.
pub fn needles() -> impl Iterator<Item = Vec2> {
    const RANKS: usize = 8;
    const APART: f32 = 0.95;
    let file = ROW / NEEDLES as f32;
    let middle = 0.5 * (NEEDLES * ROWS) as f32 - 0.5;
    (0..NEEDLES * ROWS).map(move |n| {
        Vec2::new(((n % RANKS) as f32 - 0.5 * (RANKS - 1) as f32) * APART, (n as f32 - middle) * file)
    })
}

/// One of them. The last carbon atom of its tip is at the origin.
pub fn needle() -> Vec<(Shape, Paint)> {
    vec![(Shape::limb(v(0.0, 0.17, 0.0), v(0.0, NEEDLE + 0.1, 0.0), 0.19, 0.22), Paint::Mustard)]
}

/// The same for when nobody can see its atoms.
pub fn needle_afar() -> Mesh {
    Mesh::spike([Vec3::Y * (NEEDLE + 0.1), Vec3::NEG_Y * 0.16], [0.38, 0.12], 8, Paint::Mustard)
}

/// Half the length of a drum or a roller.
pub const LONG: f32 = 0.5 * ROWS as f32 * ROW;
/// How far its journals stick out at either end, and their radius.
pub const JOURNAL: [f32; 2] = [0.9, 0.80];
/// Radius of the bore that a journal turns in, half the width of the block around it, and how far that is from the drum.
pub const BEARING: [f32; 3] = [JOURNAL[1] + 0.35, 1.9, 0.3];
/// Radius of a drum without what is on it, and of the discs between its rows of tools.
const CORE: f32 = DRUM - TOOL - 0.30;
const DISCS: f32 = CORE + 0.80;

/// Tools hang upright while they are at work, between the inner two of these angles, and point away from the axis beyond the
/// outer two.
const SWIVEL: [f32; 4] = [-1.25, -0.68, 0.80, 1.35];

/// Where the outer end of a tool is, seen from the axis of its drum, and how it is turned, when the drum has turned by
/// `angle` since the tool was at the bottom. While it is at work, it keeps pace with the block and hangs upright.
pub fn tool_at(angle: f32) -> Affine3A {
    let [a, b, c, d] = SWIVEL;
    let loose = 1.0 - ramp(a, b, angle) * (1.0 - ramp(c, d, angle));
    let along = angle + (angle.sin() - angle) * loose;
    Affine3A::from_rotation_translation(
        Quat::from_rotation_z(angle * loose),
        DRUM * Vec3::new(along, -angle.cos(), 0.0),
    )
}

/// The same for a tool that leans over the block while it is at work: by so much, about its outer end. In time before it meets
/// the next one, it stands like all others.
pub fn leaning(angle: f32, lean: f32) -> Affine3A {
    const AT_WORK: [f32; 2] = [0.42, 0.85];
    tool_at(angle) * Affine3A::from_rotation_z(lean * (1.0 - ramp(AT_WORK[0], AT_WORK[1], angle.abs())))
}

/// The room that a tool needs on its drum, axis along z, on all of its ways: that of the tool which points along x.
fn room_of_tool() -> Shape {
    /// Half the width of a tool, and as far as the atoms of another part have to stay away from its own.
    const WIDE: f32 = 0.43;
    const FREE: f32 = 0.34;
    const WAYS: usize = 32;
    // Beyond the discs, nothing is in its way.
    let ends = [DRUM - DISCS - 0.6, TOOL + FREE];
    let tool =
        Shape::rod(Vec3::Y, WIDE + FREE, 0.5 * (ends[1] - ends[0]), 0.1).at(Vec3::Y * 0.5 * (ends[0] + ends[1]));
    Shape::union((0..=WAYS).map(|way| {
        let angle = SWIVEL[0] + (SWIVEL[3] - SWIVEL[0]) * way as f32 / WAYS as f32;
        let seen = Affine3A::from_rotation_z(0.25 * TAU - angle) * tool_at(angle);
        tool.clone().turned(Mat3::from(seen.matrix3)).at(seen.translation.into())
    }))
}

/// Journals at both ends of something that turns about z, and as solid as they are: a thin shaft would shake too much.
fn turning(body: Shape) -> Shape {
    Shape::union([body, Shape::rod(Vec3::Z, JOURNAL[1], LONG + JOURNAL[0], 0.08)])
}

/// A wheel for takers without them, axis along z.
pub fn hub() -> Vec<(Shape, Paint)> {
    vec![(turning(Shape::rod(Vec3::Z, HUB, LONG, 0.1)), Paint::Mustard)]
}

/// The same for when nobody can see its atoms: with its takers, which have so many sides, or without.
pub fn hub_afar(sides: Option<u32>) -> Mesh {
    /// Its takers: how thick they are so far from their ends.
    const TAKER: [[f32; 2]; 3] = [[TAKING - HUB, 0.24], [0.27, 0.22], [0.0, 0.10]];
    let mut hub = journals_afar(Paint::Mustard);
    let Some(sides) = sides else {
        hub.append(&bar(LONG, HUB + 0.2, 10, Paint::Mustard));
        return hub;
    };
    hub.append(&bar(LONG, HUB, 2 * sides, Paint::Mustard));
    for (z, taker) in rows().flat_map(|z| (0..TAKERS).map(move |taker| (z, taker))) {
        let out = Vec2::from_angle(TAU * taker as f32 / TAKERS as f32).extend(0.0);
        hub.append(&Mesh::turned([out * TAKING + Vec3::Z * z, out], &TAKER, sides, Paint::Tool));
    }
    hub
}

/// Where a chain turns: a disc, axis along x.
pub fn sprocket() -> Vec<(Shape, Paint)> {
    vec![(Shape::rod(Vec3::X, 0.70, 0.17, 0.05), Paint::Mustard)]
}

/// What holds a journal: a block with a bore along z, from 0 to 1. The painter stretches it as far as it has to reach.
pub fn bearing() -> Vec<(Shape, Paint)> {
    let [bore, half, _] = BEARING;
    let block = Shape::span(v(-half, -half, 0.0), v(half, half, 1.0), 0.0);
    vec![(block.minus(Shape::rod(Vec3::Z, bore, 2.0, 0.0)), Paint::Slate)]
}

/// A drum without its tools, axis along z: solid, with discs between the rows of tools, and room for each to swing in.
pub fn drum() -> Vec<(Shape, Paint)> {
    let room = room_of_tool().around(Vec3::Z, TIPS);
    let room = Shape::union(rows().map(|z| room.clone().at(Vec3::Z * z)));
    let body = turning(Shape::rod(Vec3::Z, CORE, LONG, 0.12));
    // None at the ends, where it would hide the tools.
    let discs = Shape::rod(Vec3::Z, DISCS, LONG - 0.5 * ROW, 0.12).minus(room.clone());
    vec![(body.minus(room), Paint::Coral), (discs, Paint::Mustard)]
}

/// The outline of a tool, for when nobody can see its atoms: how far from its end it is how thick, from its root to its end.
/// Behind its last stretch, it is germanium.
const FINE_TOOL: [[f32; 2]; 5] = [[1.06, 0.30], [0.92, 0.48], [0.34, 0.50], [0.20, 0.34], [0.0, 0.16]];
/// The same for when it is even smaller.
const ROUGH_TOOL: [[f32; 2]; 3] = [[TOOL - 0.12, 0.46], [0.24, 0.50], [0.0, 0.18]];

/// And for when it is hardly larger than a pixel.
const RIDGE: [[f32; 2]; 2] = [[TOOL - 0.12, 0.50], [0.0, 0.26]];

/// A tool with its end at `end`, which points `out`, with so many sides and this `outline`.
fn plain_tool(end: Vec3, out: Vec3, sides: u32, outline: &[[f32; 2]]) -> Mesh {
    let (body, point) = (&outline[..outline.len() - 1], &outline[outline.len() - 2..]);
    let mut tool = Mesh::turned([end, out], body, sides, Paint::Tool);
    tool.append(&Mesh::turned([end, out], point, sides, Paint::Germanium));
    tool
}

/// A tool as it hangs over a block, with its end at the origin.
pub fn tool() -> Mesh {
    plain_tool(Vec3::ZERO, Vec3::NEG_Y, 8, &FINE_TOOL)
}

/// The tools in one row of a drum, `z` from its middle, with so many sides.
pub fn tools(z: f32, sides: u32) -> Mesh {
    let mut row = Mesh::default();
    for tip in 0..TIPS {
        let out = Vec2::from_angle(TAU * tip as f32 / TIPS as f32).extend(0.0);
        row.append(&plain_tool(out * DRUM + Vec3::Z * z, out, sides, &ROUGH_TOOL));
    }
    row
}

/// A roller that takes molecules from the duct, axis along z. Its pockets are snug around a molecule that lies along the
/// axis, or `across` it.
pub fn roller(across: bool) -> Vec<(Shape, Paint)> {
    let body = turning(Shape::rod(Vec3::Z, ROLL - 0.02, LONG, 0.12));
    let pockets = rows().map(|z| {
        let (along, wide) = if across { (Vec3::Y, v(0.0, 0.54, 0.37)) } else { (Vec3::Z, v(0.0, 0.32, 0.46)) };
        let site = Shape::limb(v(POCKET, 0.0, z) - 0.17 * along, v(POCKET, 0.0, z) + 0.17 * along, 0.37, 0.37);
        let mouth = Shape::span(v(POCKET, 0.0, z) - wide, v(ROLL + 0.5, 0.0, z) + wide, 0.0);
        Shape::union([site, mouth]).around(Vec3::Z, SITES)
    });
    vec![(body.minus(Shape::union(pockets)), Paint::Ivory)]
}

/// What is left of a drum from very far away: a core, and a ridge for every row of tools along it.
pub fn drum_afar() -> Mesh {
    let mut drum = journals_afar(Paint::Coral);
    drum.append(&bar(LONG, CORE, 10, Paint::Coral));
    drum.append(&bar(LONG - 0.5 * ROW, CORE + 0.40, 10, Paint::Mustard));
    for tip in 0..TIPS {
        let out = Vec2::from_angle(TAU * tip as f32 / TIPS as f32).extend(0.0);
        let mut ridge = Mesh::turned([out * DRUM, out], &RIDGE, 3, Paint::Tool);
        ridge.vertices.iter_mut().for_each(|vertex| vertex.position[2] *= LONG / 0.70);
        drum.append(&ridge);
    }
    drum
}

/// The same for a roller.
pub fn roller_afar() -> Mesh {
    let mut roller = journals_afar(Paint::Ivory);
    roller.append(&bar(LONG, ROLL - 0.02, 12, Paint::Ivory));
    roller
}

fn journals_afar(paint: Paint) -> Mesh {
    bar(LONG + JOURNAL[0], JOURNAL[1], 6, paint)
}

/// A bar along z, `half` as long, with so many sides. Its rear end, which nobody sees, is open.
fn bar(half: f32, radius: f32, sides: u32, paint: Paint) -> Mesh {
    Mesh::spike([Vec3::NEG_Z * half, Vec3::Z * half], [radius; 2], sides, paint)
}

/// Half the depth of a bay.
const DEEP: f32 = 0.5 * crate::machines::DEPTH * BAY;
/// Half the height of the space in a bay.
pub const TALL: f32 = (0.5 * crate::machines::HEIGHT - 0.5 * crate::machines::WALL) * BAY;
/// Where the sorting rotors of a bulkhead are along its depth. The first is right behind the window.
pub const ROTORS: [f32; 3] = [13.0, 3.5, -6.0];

/// The floor of the duct for the gas: its middle, and half its thickness.
pub const DUCT: [f32; 2] = [6.8, 0.3];
/// The same for the floor of the sorting chambers. The belt passes below.
pub const PASSAGE: [f32; 2] = [1.9, 0.2];
/// How high the axes of the sorting rotors are.
pub const AXES: f32 = 7.0;

/// The wall between two sorting chambers, measured from the axes of its rotors, with round openings that they nearly
/// fill.
pub fn bulkhead() -> Vec<(Shape, Paint)> {
    let (low, high) = (PASSAGE[0] + PASSAGE[1] - AXES, TALL - AXES);
    let slab = Shape::span(v(-1.5, low, -DEEP + 0.4), v(1.5, high, ROTORS[0] + 1.05), 0.0);
    let openings = ROTORS.map(|z| Shape::rod(Vec3::Z, ROTOR + 0.42, 1.32, 0.0).at(Vec3::Z * z));
    vec![(slab.minus(Shape::union(openings)), Paint::Ivory)]
}

/// Small molecules, centred on the origin with their long axis along x. Bond lengths from experiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Molecule {
    /// C₂H₂, the feedstock.
    Acetylene,
    /// A single hydrogen atom.
    Hydrogen,
    /// CO₂.
    CarbonDioxide,
    /// N₂.
    Nitrogen,
    /// H₂O.
    Water,
    /// H₂.
    Dihydrogen,
    /// CH₄, which hydrogen makes of diamond.
    Methane,
}

impl Molecule {
    /// Atoms of the molecule, nm.
    pub fn atoms(self) -> Vec<Atom> {
        let at = |x: f32, y: f32, paint| Atom::new(v(x, y, 0.0), paint);
        let pair = |x: f32, paint| [at(-x, 0.0, paint), at(x, 0.0, paint)];
        match self {
            Self::Acetylene => [pair(0.0601, Paint::Carbon), pair(0.1664, Paint::Hydrogen)].concat(),
            Self::Hydrogen => vec![at(0.0, 0.0, Paint::Hydrogen)],
            Self::CarbonDioxide => {
                [vec![at(0.0, 0.0, Paint::Carbon)], pair(0.1163, Paint::Oxygen).to_vec()].concat()
            }
            Self::Nitrogen => pair(0.0549, Paint::Nitrogen).to_vec(),
            Self::Water => vec![
                at(0.0, 0.0065, Paint::Oxygen),
                at(-0.0757, -0.0521, Paint::Hydrogen),
                at(0.0757, -0.0521, Paint::Hydrogen),
            ],
            Self::Dihydrogen => pair(0.0371, Paint::Hydrogen).to_vec(),
            Self::Methane => {
                const ALONG: f32 = 0.0629; // of 0.109, along each axis
                let corners = [v(1.0, 1.0, 1.0), v(1.0, -1.0, -1.0), v(-1.0, 1.0, -1.0), v(-1.0, -1.0, 1.0)];
                let hydrogens = corners.map(|corner| Atom::new(ALONG * corner, Paint::Hydrogen));
                [vec![at(0.0, 0.0, Paint::Carbon)], hydrogens.to_vec()].concat()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_survives_carving() {
        for part in [rotor(), axle(), drum(), roller(false), roller(true), hub(), sprocket()] {
            for (shape, paint) in part {
                assert!(
                    crate::Crystal::carve(&[(shape, paint)]).atoms.len() > 100,
                    "{paint:?} part has nearly no atoms"
                );
            }
        }
    }

    /// The shaft of a drum with so many tools around it.
    fn shaft(tips: usize) -> apm_core::beam::Beam {
        beam(CORE + (tips as f32 - TIPS as f32) * PITCH / TAU)
    }

    /// Something as thick as that, nm, in the bearings of a drum.
    fn beam(core: f32) -> apm_core::beam::Beam {
        use apm_core::{
            beam::{Beam, Held, round},
            joint::DIAMOND_MODULUS,
        };
        // Atoms reach a little further than their centres.
        let radius = f64::from(core + 0.08) * 1e-9;
        // It is held in the middle of what is inside a bearing.
        let length = f64::from(2.0 * LONG + BEARING[2] + JOURNAL[0]) * 1e-9;
        Beam { length, inertia: round(radius), modulus: DIAMOND_MODULUS, held: Held::AtBothEnds }
    }

    /// What the list of gaps says about drums that bend when their tools let go.
    #[test]
    fn drums_hardly_bend_when_their_tools_let_go() {
        /// What one tool pulls with, N: an estimate from quantum chemistry.
        const PULL: f64 = 5e-9;
        let all_at_once = |tips: usize| shaft(tips).sags(ROWS as f64 * PULL);
        assert!((0.04e-9..0.06e-9).contains(&all_at_once(TIPS)), "{} m", all_at_once(TIPS));
        assert!(all_at_once(7) / all_at_once(TIPS) > 7.0);
        let one_by_one = PULL / shaft(TIPS).stiffness();
        assert!((0.008e-9..0.015e-9).contains(&one_by_one), "{one_by_one} m");
    }

    /// Heat may not shake a drum any further than its tools can stand: that takes 35 newtons a metre, tools and all.
    #[test]
    fn drums_are_stiff_enough() {
        let drum = shaft(TIPS);
        assert!(drum.stiffness() > 55.0, "{} N/m", drum.stiffness());
        assert!(drum.wobble() < 0.01e-9, "{} m", drum.wobble());
        let hub = beam(HUB);
        assert!(hub.stiffness() > 35.0, "{} N/m", hub.stiffness());
        assert!(hub.wobble() < 0.012e-9, "{} m", hub.wobble());
    }

    #[test]
    fn tools_are_whole_rows_of_atoms_apart() {
        let (row, pair) = (DIAMOND, DIAMOND / 2f32.sqrt());
        let [rows, pairs] = [PITCH / row, ROW / pair].map(f32::round);
        assert!((PITCH - rows * row).abs() < 1e-5 && (ROW - pairs * pair).abs() < 1e-5);
        assert_eq!(STEPS, (rows * pairs) as usize);
        // Every layer is shifted by half a row against the one below, and begins on the other foot.
        assert_eq!(LAYERS % 2, 0, "blocks end as they begin");
    }

    /// Between a wheel and its wall there is no room for a molecule, but in a pocket. Shapes say where the middles of atoms
    /// are.
    #[test]
    fn no_gas_gets_past_a_rotor() {
        /// How thick carbon and hydrogen are from there, and how wide the narrowest molecule in the gas is: water.
        const THICK: f32 = 0.15;
        const NARROWEST: f32 = 0.27;
        // Turned so that no pocket is in the middle of the wall.
        let wheel = rotor()[0].0.clone().turned(Mat3::from_rotation_z(0.5 * TAU / POCKETS as f32));
        let wheel = Shape::union([wheel, axle()[0].0.clone()]);
        let wall = bulkhead()[0].0.clone();
        let room = |p: Vec3| wheel.distance(p).min(wall.distance(p + Vec3::Z * ROTORS[1]));
        let grid = |n: i32| n as f32 * 0.03;
        let widest =
            (-160..=160).flat_map(|y| (-50..=50).map(move |z| Vec3::new(0.0, grid(y), grid(z)))).map(room);
        let widest = widest.fold(0.0, f32::max);
        assert!(2.0 * (widest - THICK) < NARROWEST, "a gap {} wide", 2.0 * (widest - THICK));
    }

    /// While a wheel turns, no hydrogen of it comes near one of its axle, at whatever angle.
    #[test]
    fn a_rotor_turns_freely() {
        /// Closer than this, two hydrogens that are not bonded push each other away hard, nm.
        const ROOM: f32 = 0.24;
        let ring = |parts: &[(Shape, Paint)]| -> Vec<Vec2> {
            let atoms = crate::Crystal::carve(parts).visible();
            let places = atoms.iter().map(|atom| Vec3::from(atom.position));
            places.map(|at| Vec2::new(at.truncate().length(), at.z)).filter(|at| at.x < 1.8).collect()
        };
        let (wheel, axle) = (ring(&rotor()), ring(&axle()));
        let nearest = wheel.iter().flat_map(|a| axle.iter().map(|b| a.distance(*b))).fold(f32::MAX, f32::min);
        assert!(nearest > ROOM, "{nearest} nm");
        let widest = |ring: &[Vec2]| ring.iter().map(|at| at.x).fold(0.0, f32::max);
        let bore = wheel.iter().map(|at| at.x).fold(f32::MAX, f32::min);
        assert!(widest(&axle) > bore + 0.1, "the cap keeps the wheel on its axle");
    }

    /// A journal has room to turn in its bore, on all sides, and there is enough of the block left around it.
    #[test]
    fn journals_have_a_bore_to_turn_in() {
        let [bore, half, _] = BEARING;
        let block = &bearing()[0].0;
        for shape in [drum(), roller(false), hub()] {
            let widest = (0..64).map(|n| {
                let way = Vec3::from((Vec2::from_angle(n as f32 / 64.0 * TAU), 0.0));
                let is_shaft = |far: f32| {
                    let at = way * far + Vec3::Z * (LONG + 0.5 * JOURNAL[0]);
                    shape.iter().any(|(shape, _)| shape.distance(at) < 0.0)
                };
                (0..200).map(|step| 0.01 * step as f32).filter(|far| is_shaft(*far)).fold(0.0, f32::max)
            });
            let widest = widest.fold(0.0, f32::max);
            assert!(widest > 0.5 && bore - widest > 0.3, "a shaft of {widest} nm in a bore of {bore}");
        }
        assert!(block.distance(v(0.0, 0.0, 0.5)) > 0.9 * bore && half - bore > 0.7);
        // Those of a drum and of the roller above it stand side by side.
        assert!(2.0 * half < DRUM + POCKET);
    }

    #[test]
    fn a_finished_block_fits_the_hatch() {
        // What the last chamber takes over from its feeders: the size of a car, shrunk by a third sixteen times.
        let height = LAYERS as f32 * LAYER;
        assert!((height / (BAY * 0.2250) - 1.0).abs() < 0.01, "{height} nm in a bay of {BAY} nm");
    }

    #[test]
    fn drum_and_roller_fit_between_block_and_ceiling() {
        let top_of_block = crate::machines::TABLE * BAY + LAYERS as f32 * LAYER;
        let top_of_roller = top_of_block + 2.0 * DRUM + 2.0 * POCKET + 0.2;
        assert!(top_of_roller < TALL - 0.1, "{top_of_roller} nm, but the ceiling is at {TALL} nm");
    }

    #[test]
    fn acetylene_has_textbook_bond_lengths() {
        let atoms = Molecule::Acetylene.atoms();
        let distance = |a: usize, b: usize| Vec3::from(atoms[a].position).distance(atoms[b].position.into());
        assert!((distance(0, 1) - 0.1203).abs() < 5e-4);
        assert!((distance(1, 3) - 0.1063).abs() < 5e-4);
    }

    #[test]
    fn what_is_left_of_parts_from_afar_is_as_large_as_they_are() {
        for (afar, radius, most) in
            [(drum_afar(), DRUM, 150), (roller_afar(), ROLL - 0.02, 60), (hub_afar(None), HUB + 0.2, 60)]
        {
            let reach = |pick: fn(Vec3) -> f32| {
                afar.vertices.iter().map(|vertex| pick(Vec3::from(vertex.position))).fold(0.0, f32::max)
            };
            assert!((reach(|at| at.truncate().length()) - radius).abs() < 0.15);
            assert!((reach(|at| at.z.abs()) - LONG - JOURNAL[0]).abs() < 1e-3);
            assert!(afar.indices.len() / 3 < most, "{} triangles", afar.indices.len() / 3);
        }
    }

    #[test]
    fn binding_sites_leave_room_for_acetylene_but_hold_it_close() {
        let pockets = |across: bool, along: Vec3| rows().map(move |z| (roller(across), v(POCKET, 0.0, z), along));
        let rotor = (rotor(), Vec3::X * ROTOR, Vec3::Z);
        for (parts, place, along) in pockets(false, Vec3::Z).chain(pockets(true, Vec3::Y)).chain([rotor]) {
            let atoms = crate::Crystal::carve(&parts).visible();
            for guest in Molecule::Acetylene.atoms() {
                let p = place + along * guest.position[0];
                let nearest = atoms.iter().map(|a| p.distance(a.position.into())).fold(f32::MAX, f32::min);
                assert!((0.16..0.45).contains(&nearest), "nearest wall atom at {nearest} nm");
            }
        }
    }
}
