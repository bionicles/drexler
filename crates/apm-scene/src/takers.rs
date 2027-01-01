//! How a loaded tool loses its two hydrogens, and where they go, and how the top of a block gets some: the atoms of takers, of the germanium that loosens their grip,
//! and of the crystals that they put the hydrogen on.
//!
//! All shapes are those of the quantum trials. Where it says so, places are from [`apm_md`]'s data: `ridge_tool.txt` for the
//! tool with its pair, `second_hydrogen.xyz` for what stands on it in between, and `onto_germanium.xyz` for the crystal.
//! Lengths are nanometres.

use apm_geom::{
    Paint,
    crystal::{Atom, CH_BOND, bake_openness},
    mill::{HUB, TAKING},
};
use apm_md::{
    build::{
        Tool,
        ridge_tool::{self, Part},
    },
    element::Element,
};
use glam::{Affine3A, DVec3, Mat3, Quat, Vec3};

use crate::{
    ease::{linstep, ramp, smoother},
    layer::Hand,
    library::{capped, mirrored},
};

/// Carbon atoms between a post and the end of a taker, and how far the last is from the post, if it is straight.
const REACH: [f32; 2] = [0.146, 0.267];
/// How long a post is.
const POST: f32 = TAKING - HUB - REACH[1];
/// How far a post leans to the side, in radians, while its taker lets go of its hydrogen.
const LEANS: f32 = 0.466;
/// From the hydrogen that a taker is about to let go of, how far to the side and how far back these are: the end of its
/// post, its two carbon atoms, and the germanium that loosens the hydrogen.
const LETTING_GO: [[f32; 2]; 4] = [[0.173, 0.313], [0.107, 0.182], [0.006, 0.113], [-0.185, 0.192]];
/// How far the hydrogen is to the side then, from where the post is held, and from the axis of the wheel.
const GOES: [f32; 2] = [
    -POST * 0.449 - LETTING_GO[0][0], // the sine of that angle
    HUB + POST * 0.893 + LETTING_GO[0][1],
];
/// How far the germanium draws back when it is not needed: to the side and towards the axis.
const AWAY: [f32; 2] = [0.03, 0.22];

/// What a tool carries, in its own axes: two carbon atoms, and the hydrogens that are left on them.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    /// The first carries the hydrogen that is taken first.
    pub carbon: [Vec3; 2],
    /// In the same order.
    pub hydrogen: [Option<Vec3>; 2],
}

impl Load {
    /// Places from the trials: the two carbon atoms, and then the hydrogens that are left.
    fn placed(when: Part, hand: Hand) -> Vec<Vec3> {
        ridge_tool::carried(when).iter().map(|at| hand.turn_around(mirrored(at.as_vec3().to_array()))).collect()
    }

    /// Acetylene that has just bonded.
    pub fn whole(hand: Hand) -> Self {
        let [a, b, first, second] = Self::placed(Part::Whole, hand)[..] else { panic!("it has four atoms") };
        Self { carbon: [a, b], hydrogen: [Some(first), Some(second)] }
    }

    /// What is left of it after the first taker: both carbon atoms, and the second hydrogen.
    fn left(hand: Hand) -> [Vec3; 3] {
        Self::placed(Part::Left, hand).try_into().expect("three atoms are left")
    }

    /// Acetylene so many beats after both of its hydrogens were taken, one after the other. Before, these are negative.
    pub fn after(taken: [f32; 2], hand: Hand) -> Self {
        /// Beats until what is left has come to rest.
        const SWINGS: f32 = 0.4;
        let (whole, left, pair) = (Self::whole(hand), Self::left(hand), Self::placed(Part::Pair, hand));
        let [fell, lain] = taken.map(|ago| smoother(linstep(0.0, SWINGS, ago)));
        let carbon = |n: usize| whole.carbon[n].lerp(left[n], fell).lerp(pair[n], lain);
        let second = whole.hydrogen[1].map(|at| at.lerp(left[2], fell));
        Self {
            carbon: [carbon(0), carbon(1)],
            hydrogen: [whole.hydrogen[0].filter(|_| taken[0] < 0.0), second.filter(|_| taken[1] < 0.0)],
        }
    }

    /// Where the hydrogen is that a taker fetches first or second, and the carbon that it is bonded to.
    pub fn goal(which: usize, hand: Hand) -> [Vec3; 2] {
        let (whole, left) = (Self::whole(hand), Self::left(hand));
        if which == 0 { [whole.hydrogen[0].expect("it has one"), whole.carbon[0]] } else { [left[2], left[1]] }
    }

    /// How acetylene lies that a tool takes up, as a turn of one that lies along x.
    pub fn lies(hand: Hand) -> Quat {
        let [a, b] = Self::whole(hand).carbon;
        Quat::from_rotation_arc(Vec3::X, (a - b).with_y(0.0).normalize())
    }
}

/// How far from the axis of its wheel a taker holds its hydrogen, and how far from the hydrogen on a tool its last carbon is
/// when that goes over.
pub const HOLDS: f32 = TAKING + CH_BOND;
/// See above.
pub const FETCHES: f32 = 0.115;
/// How far the germanium atoms on the face of a crystal are from the axis of the wheel that serves it.
pub const FACE: f32 = GOES[1] + 0.21;
/// How far to the side of its post a taker puts the hydrogen, along the axis of the wheel.
pub const ASIDE: f32 = GOES[0];
/// How far they are from the hydrogen of a taker that closes the top of a block, when that has just fetched it from there.
pub const FETCHED: f32 = 0.21;
/// How far the axis of its wheel is above the place on the block where that hydrogen belongs. In the trial with diamond, the hydrogen went
/// over from about a tenth of a nanometre further up.
pub const OVER: f32 = GOES[1] + 0.107;

/// A taker on its wheel, seen from the axis of that, in the row through the middle. It points along x if it is straight, and
/// leans to the back.
#[derive(Clone, Copy, Debug)]
pub struct Taker {
    /// The pose of its post, which hangs down at the origin like a tool.
    pub post: Affine3A,
    /// The same for the arm with the germanium atom.
    pub arm: Affine3A,
    /// Its two carbon atoms, the last one second.
    pub carbon: [Vec3; 2],
    /// Where it holds its hydrogen.
    pub hydrogen: Vec3,
}

impl Taker {
    /// With its germanium this close: 0 is out of the way, and 1 where it loosens the hydrogen.
    pub fn new(close: f32) -> Self {
        let place = |[aside, far]: [f32; 2]| Vec3::new(far, 0.0, aside);
        let letting_go = |[aside, back]: [f32; 2]| place([GOES[0] + aside, GOES[1] - back]);
        // The germanium comes first, and only then the taker bends.
        let [bends, comes] = [ramp(0.4, 1.0, close), ramp(0.0, 0.6, close)];
        let angle = LEANS * bends;
        let end = place([-POST * angle.sin(), HUB + POST * angle.cos()]);
        let carbon = |n: usize| {
            let straight = end + Quat::from_rotation_y(angle) * Vec3::X * REACH[n];
            straight.lerp(letting_go(LETTING_GO[1 + n]), bends)
        };
        let straight = place([0.0, HOLDS]);
        let germanium = letting_go(LETTING_GO[3]) - place(AWAY) * (1.0 - comes);
        // Its free bond points at the carbon, but for these six degrees: the arm stands steeper, or it would lie on the hydrogens of a
        // wide face.
        let bond =
            Quat::from_rotation_y(6_f32.to_radians()) * (letting_go(LETTING_GO[2]) - letting_go(LETTING_GO[3]));
        let carbon = [carbon(0), carbon(1)];
        let hydrogen = straight.lerp(place(GOES), bends) - carbon[1];
        Self {
            post: Affine3A::from_rotation_translation(pointing(Quat::from_rotation_y(angle) * Vec3::X), end),
            arm: Affine3A::from_rotation_translation(pointing(bond), germanium),
            carbon,
            hydrogen: carbon[1] + (CH_BOND + (LETTING_GO[2][1] - CH_BOND) * bends) * hydrogen.normalize(),
        }
    }

    /// Where the stem of its arm stands on the wheel, and where it holds that.
    pub fn stem(&self) -> [Vec3; 2] {
        let held = self.arm.transform_point3(Vec3::Y * (ARM - 0.05));
        [held.with_x(HUB - 0.1), held]
    }
}

/// How something has to turn that hangs down, so that it points there.
fn pointing(way: Vec3) -> Quat {
    let (down, side) = (way.normalize(), Vec3::Y);
    let across = side.cross(-down).normalize();
    Quat::from_mat3(&Mat3::from_cols(across, -down, across.cross(-down)))
}

/// The end of a slim cone of diamond, as long as this, upright, with its last atom at the origin.
fn cone(long: f32, last: Paint) -> Vec<Atom> {
    /// Å.
    const MOST: f64 = 2.6;
    let tool = Tool::slender(MOST);
    let apex = tool.structure.atoms[tool.apex].position;
    let seen = |at: DVec3| mirrored((at - apex).as_vec3().to_array());
    let mut atoms = Vec::new();
    for (index, atom) in tool.structure.atoms.iter().enumerate().take(tool.inner) {
        let at = seen(atom.position);
        if at.y > long + 0.04 {
            continue;
        }
        let paint = match atom.element {
            Element::H => Paint::Hydrogen,
            _ if index == tool.apex => last,
            _ => Paint::Tool,
        };
        atoms.push(capped(at, paint, Paint::Tool));
    }
    bake_openness(&mut atoms);
    atoms
}

/// The post of a taker.
pub fn post() -> Vec<Atom> {
    cone(POST, Paint::Tool)
}

/// How long an arm is.
const ARM: f32 = 0.42;

/// The arm with the germanium atom, which is at the origin. Its bonds are longer than those of carbon.
pub fn arm() -> Vec<Atom> {
    /// How far it stands out further than the carbon whose place it takes.
    const OUT: f32 = 0.05;
    let mut arm = cone(ARM - OUT, Paint::Germanium);
    let is_carbon = |atom: &&mut Atom| atom.look[0] != Paint::Germanium as u8;
    arm.iter_mut().filter(is_carbon).for_each(|atom| atom.position[1] += OUT);
    arm
}

/// Pairs of germanium atoms on the face of a crystal, and hydrogens that it takes up.
pub const PAIRS: usize = 2;
/// See above.
pub const PLACES: usize = 2 * PAIRS;
/// From one pair to the next.
pub const APART: f32 = 0.4001;

/// Where a crystal holds its hydrogens, in the order in which they come, seen from the middle of its face, which looks along
/// x. The pairs lie along y, and side by side along z.
pub fn place(which: usize) -> Vec3 {
    let (pair, end) = (which / 2, which % 2);
    Vec3::new(0.146, [-0.177, 0.177][end], (pair as f32 - 0.5 * (PAIRS - 1) as f32) * APART)
}

/// A crystal of germanium for one row of takers, with these places filled. The pairs and the two layers below them are as in
/// the trial. All other bonds that were cut have hydrogen.
pub fn crystal(filled: std::ops::Range<usize>) -> Vec<Atom> {
    /// Half of a pair, and how far the next layers are below, and to the side.
    const HALF: f32 = 0.127;
    const BELOW: [f32; 3] = [0.127, 0.268, 0.409];
    const SPREAD: f32 = 0.195;
    /// Germanium to hydrogen.
    const BOND: f32 = 0.153;
    let ends = 0.5 * PAIRS as f32 * APART;
    let paired = |count: usize| (0..count).map(move |n| (n as f32 - 0.5 * (count - 1) as f32) * APART);
    let sides = [-1.0, 1.0];
    let mut atoms = Vec::new();
    let cap = |at: Vec3, way: Vec3| Atom::cap(at + BOND * way.normalize(), Paint::Germanium);
    for side in sides {
        atoms.extend(paired(PAIRS).map(|z| Atom::new(Vec3::new(0.0, side * HALF, z), Paint::Germanium)));
        for z in paired(PAIRS + 1) {
            let at = Vec3::new(-BELOW[0], side * SPREAD, z);
            atoms.push(Atom::new(at, Paint::Germanium));
            atoms.push(cap(at, Vec3::new(-0.6, side, 0.0)));
            if z.abs() > ends - 0.01 {
                atoms.push(cap(at, Vec3::new(0.6, 0.0, z.signum())));
            }
        }
    }
    for z in paired(PAIRS + 1) {
        let at = Vec3::new(-BELOW[1], 0.0, z);
        atoms.push(Atom::new(at, Paint::Germanium));
        if z.abs() > ends - 0.01 {
            atoms.push(cap(at, Vec3::new(-0.6, 0.0, z.signum())));
        }
    }
    atoms.extend(paired(PAIRS).map(|z| Atom::new(Vec3::new(-BELOW[2], 0.0, z), Paint::Germanium)));
    atoms.extend(filled.map(|which| Atom::cap(place(which), Paint::Germanium)));
    bake_openness(&mut atoms);
    atoms
}

/// How deep a crystal is, below its face.
pub const DEEP: f32 = 0.41;

#[cfg(test)]
mod tests {
    use super::*;

    const HANDS: [Hand; 2] = Hand::BOTH;
    /// Bonds of the trials, nm: a taker's two carbon atoms, and germanium to carbon.
    const TRIPLE: std::ops::Range<f32> = 0.112..0.136;
    const LOOSENED: std::ops::Range<f32> = 0.18..0.21;

    #[test]
    fn takers_are_whole_whatever_they_do() {
        for close in (0..=20).map(|n| n as f32 / 20.0) {
            let taker = Taker::new(close);
            let end = Vec3::from(taker.post.translation);
            let [inner, outer] = taker.carbon;
            let bonds = [end.distance(inner), inner.distance(outer), outer.distance(taker.hydrogen)];
            assert!((0.135..0.155).contains(&bonds[0]), "{close}: {bonds:?}");
            assert!(TRIPLE.contains(&bonds[1]), "{close}: {bonds:?}");
            assert!((0.10..0.12).contains(&bonds[2]), "{close}: {bonds:?}");
            let germanium = Vec3::from(taker.arm.translation).distance(outer);
            assert!(germanium > LOOSENED.start, "{close}: {germanium}");
            assert!(close < 1.0 || LOOSENED.contains(&germanium), "{germanium}");
            assert!(close > 0.0 || germanium > 0.45, "the germanium is still {germanium} away");
        }
    }

    /// The hydrogen that a taker lets go of has as far to go as at the top of its hill in the trial.
    #[test]
    fn crystals_are_where_takers_let_go() {
        let hydrogen = Taker::new(1.0).hydrogen;
        for which in 0..PLACES {
            let far = FACE - hydrogen.x;
            let pair = place(which).with_x(0.0);
            assert!((0.19..0.23).contains(&far), "{far}");
            assert!((pair.y.abs() - 0.177).abs() < 1e-3);
        }
        let atoms = crystal(0..PLACES);
        let of = |paint: Paint| atoms.iter().filter(move |atom| atom.look[0] == paint as u8);
        for hydrogen in of(Paint::Hydrogen) {
            let at = Vec3::from(hydrogen.position);
            let bond = of(Paint::Germanium).map(|atom| at.distance(atom.position.into())).fold(1.0, f32::min);
            assert!((0.145..0.16).contains(&bond), "{at} is {bond} from germanium");
        }
        let close = of(Paint::Germanium)
            .flat_map(|a| of(Paint::Germanium).map(move |b| Vec3::from(a.position).distance(b.position.into())));
        let nearest = close.filter(|far| *far > 0.0).fold(1.0, f32::min);
        assert!((0.23..0.26).contains(&nearest), "{nearest}");
    }

    #[test]
    fn a_load_loses_one_hydrogen_after_the_other() {
        for hand in HANDS {
            let left = |taken: [f32; 2]| Load::after(taken, hand).hydrogen.iter().flatten().count();
            assert_eq!([left([-1.0, -3.0]), left([0.5, -1.0]), left([3.0, 0.5])], [2, 1, 0]);
            for beats in (0..80).map(|n| n as f32 * 0.05) {
                let Load { carbon: [a, b], hydrogen } = Load::after([beats - 1.0, beats - 3.3], hand);
                assert!((0.08..0.16).contains(&a.distance(b)), "{beats}: {} between carbons", a.distance(b));
                for (hydrogen, carbon) in hydrogen.into_iter().zip([a, b]) {
                    let bond = hydrogen.map_or(CH_BOND, |at| at.distance(carbon));
                    assert!((0.08..0.13).contains(&bond), "{beats}: {bond}");
                }
            }
            // Takers come from below, and stand in line with the bond that they break: they lean along the axis of their wheel, and hardly
            // the way that it turns.
            for which in 0..2 {
                let [hydrogen, carbon] = Load::goal(which, hand);
                let bond = (hydrogen - carbon).normalize();
                assert!((0.8..0.95).contains(&-bond.y) && bond.x.abs() < 0.2, "{which}: {bond}");
            }
        }
    }

    /// Takers and their arms fit side by side.
    #[test]
    fn neighbours_leave_each_other_room() {
        use apm_geom::mill::ROW;
        let places = |atoms: Vec<Atom>, pose: Affine3A| -> Vec<Vec3> {
            atoms.iter().map(|atom| pose.transform_point3(atom.position.into())).collect()
        };
        for close in (0..=10).map(|n| n as f32 / 10.0) {
            let taker = Taker::new(close);
            let (post, arm) = (places(post(), taker.post), places(arm(), taker.arm));
            let nearest = |shift: f32| {
                let pairs = post.iter().flat_map(|a| arm.iter().map(move |b| a.distance(*b + Vec3::Z * shift)));
                pairs.fold(9.0, f32::min)
            };
            assert!(nearest(0.0) > 0.17, "{close}: {} nm from its own arm", nearest(0.0));
            assert!(nearest(ROW) > 0.17, "{close}: {} nm from the next one's arm", nearest(ROW));
        }
    }
}
