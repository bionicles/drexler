//! The latch between two blocks: rails with bolts, as simulated by the example `bolt` in `apm-md`. In nanometres.
//!
//! Rails run along *z* through the underside of the upper block. From each of them hang bolts whose heads reach through a slot
//! into the block below. The slot has wide holes, half a pitch away from the heads. Once all rails are pushed that far,
//! every head stands in a hole, and the blocks come apart. The joint is the plane *y* = 0.
//!
//! Mills make all of it, layer by layer, and can only lay atoms on atoms. So everything stands on end there, and all measures
//! are whole numbers of layers, or of the pairs and rows in a layer. A slot is where no tool lays anything. Each block, and
//! each piece of a rail, begins with what is widest: the lips, and the bolt. Higher up, there is only less of it, so no
//! atom ever has to be laid over an edge. [`Cut::keeps`] says for every pair whether it is laid.

use std::ops::Range;

use apm_core::strategy::latch::pattern::{
    APART, BEHIND, FILM, LIP, OFFSET, PIN_LAYERS, PIN_ROWS, RAILS, RIDGE, ROOF, SHANK, TALL, THICK, WIDTHS,
    advance, head,
};
use glam::{Vec3, Vec3Swizzles};

use crate::{
    crystal::DIAMOND,
    mesh::Mesh,
    mill::{LAYER, ROWS, TIPS_PER_BLOCK},
    palette::Paint,
    shape::Aabb,
};

/// From one row of atoms to the next, and from one pair in a row to the next, nm.
pub const ACROSS: f32 = DIAMOND;
/// See above. It is just as long as two layers are thick.
pub const ALONG: f32 = 2.0 * LAYER;
/// Rows and pairs in a whole layer of a block.
pub const LONG: i32 = 6 * (TIPS_PER_BLOCK as i32 - 1);
/// See above.
pub const WIDE: i32 = 6 * ROWS as i32;

/// The computer block in the tour. One mesh is one mill output.
pub const PITCH: [f32; 2] = [APART as f32 * ACROSS, FILM as f32 * LAYER];
/// How far a rail moves to let go.
pub const TRAVEL: f32 = 0.5 * PITCH[1];
/// Rails and heads per rail.
pub const UNITS: [usize; 2] = [RAILS, 1];

const NECK: i32 = WIDTHS[0];
const HEAD: i32 = WIDTHS[1];
const OPEN: i32 = WIDTHS[2];
const ROOM: i32 = WIDTHS[3];
/// Where the back of the rail is in its mill.
const FOOT: i32 = THICK;
/// Depth of the lower slots, then of the guides with room for the key.
pub const SLOT_DEPTH: f32 = (LIP + BEHIND) as f32 * ALONG;
/// Depth to the ceiling over a rail.
pub const DEEP: f32 = SLOT_DEPTH + ROOF as f32 * ALONG;

/// What a mill makes for latches: not whole blocks, but some with slots, and rails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// The lower block of a joint, whose slots have holes. The front of the block in the mill is its top in the joint.
    Slots,
    /// The upper block, with slots for the rails, but no holes.
    Guides,
    /// Rails, side by side as they go into a block, each with a bolt.
    Rails,
}

impl Cut {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Slots, Self::Guides, Self::Rails];

    /// Half the width of a slot, or of a rail, in rows, for pair number `pair` across the belt and layer number `layer`, in a
    /// block with `tall` layers.
    fn half(self, tall: usize, pair: i32, layer: usize) -> i32 {
        let is_bolted = layer < head(tall);
        match (self, WIDE - 1 - pair) {
            // No last layer. The press sets alternate pieces one layer
            // forward. Moving a cut within one crystal leaves the rows in phase.
            (Self::Slots, _) if layer >= tall - OFFSET => APART,
            (Self::Slots, deep) if deep < LIP => {
                if layer < head(tall) + OFFSET {
                    OPEN
                } else {
                    ROOM
                }
            }
            (Self::Guides, deep) if deep < LIP => OPEN,
            (Self::Slots, deep) if deep < LIP + BEHIND => ROOM,
            (Self::Guides, deep) if deep < LIP + BEHIND + ROOF => ROOM,
            (Self::Slots | Self::Guides, _) => 0,
            (Self::Rails, _) => match pair - FOOT {
                -1 if layer < RIDGE => HEAD,
                0..THICK => HEAD,
                THICK..TALL if !is_bolted => 0,
                at if (THICK..TALL - THICK).contains(&at) => NECK,
                at if (TALL - THICK..TALL).contains(&at) => HEAD,
                _ => 0,
            },
        }
    }

    /// Whether a pair is laid whose middle is so many rows from the rear of a block: that is a whole number in every other
    /// layer, and a half more in the others. On a wall, there is only half a row, which is laid as acetylene: see
    /// [`Self::closes`].
    pub fn keeps(self, tall: usize, row: f32, pair: i32, layer: usize) -> bool {
        let half = self.half(tall, pair, layer) as f32;
        let off = (row.rem_euclid(APART as f32) - 0.5 * APART as f32).abs();
        if self == Self::Rails { off < half } else { off > half || half == 0.0 }
    }

    /// Whether there is a wall `row` rows from the rear of a block, on which half a row is laid: 1 if the diamond is in front of
    /// it, and −1 if it is behind.
    pub fn closes(self, tall: usize, row: i32, pair: i32, layer: usize) -> Option<i32> {
        let half = self.half(tall, pair, layer);
        let off = row.rem_euclid(APART) - APART / 2;
        let outwards = if self == Self::Rails { -off.signum() } else { off.signum() };
        (half > 0 && off.abs() == half).then_some(outwards)
    }

    /// The diamond in some of the layers and rows of a block with `tall` layers, as boxes: from where to where, in rows, layers
    /// and pairs.
    pub fn boxes(self, tall: usize, rows: Range<i32>, layers: Range<usize>) -> Vec<[Vec3; 2]> {
        let mut found: Vec<[Vec3; 2]> = vec![];
        // Stretches of layers, and of pairs in them, that look the same.
        let mut low = layers.start;
        while low < layers.end {
            let look = |layer: usize| -> Vec<i32> { (0..WIDE).map(|pair| self.half(tall, pair, layer)).collect() };
            let same = look(low);
            let high = (low + 1..layers.end).find(|&layer| look(layer) != same).unwrap_or(layers.end);
            let mut back = 0;
            while back < WIDE {
                let half = same[back as usize];
                let front = (back + 1..WIDE).find(|&pair| same[pair as usize] != half).unwrap_or(WIDE);
                for [from, to] in self.stretches(&rows, half) {
                    let corner = |x: i32, y: usize, z: i32| Vec3::new(x as f32, y as f32, z as f32);
                    // A change at the ridge need not split the neck or the head.
                    let a = corner(from, low, back);
                    let b = corner(to, high, front);
                    if let Some([_, top]) = found
                        .iter_mut()
                        .find(|[base, top]| top.y == a.y && base.xz() == a.xz() && top.xz() == b.xz())
                    {
                        top.y = b.y;
                    } else {
                        found.push([a, b]);
                    }
                }
                back = front;
            }
            low = high;
        }
        found
    }

    /// Where there is diamond between two rows, if slots or rails are so wide.
    fn stretches(self, rows: &Range<i32>, half: i32) -> Vec<[i32; 2]> {
        let middle = |n: i32| n * APART + APART / 2;
        let near = rows.start.div_euclid(APART) - 1..rows.end.div_euclid(APART) + 1;
        let each: Vec<[i32; 2]> = match self {
            Self::Rails if half == 0 => vec![],
            Self::Rails => near.map(|n| [middle(n) - half, middle(n) + half]).collect(),
            Self::Slots | Self::Guides if half == 0 => vec![[rows.start, rows.end]],
            Self::Slots | Self::Guides => near.map(|n| [middle(n) + half, middle(n + 1) - half]).collect(),
        };
        let within = each.into_iter().map(|[from, to]| [from.max(rows.start), to.min(rows.end)]);
        within.filter(|[from, to]| from < to).collect()
    }
}

/// How far in front of its place in the mill a set of rails is once it is in a block with [`Cut::Guides`], nm: the rails are
/// two pairs clear of the guide lips.
pub const FORWARD: f32 = (WIDE - LIP - (BEHIND + THICK) / 2 - FOOT) as f32 * ALONG;
/// From where to where a rail reaches in its mill, without its bolts, from the back of the block, nm.
pub const BAR: [f32; 2] = [FOOT as f32 * ALONG, (FOOT + THICK) as f32 * ALONG];

/// How large a mesh is, along *x* and *z*.
pub fn size() -> [f32; 2] {
    [PITCH[0] * UNITS[0] as f32, PITCH[1] * UNITS[1] as f32]
}

/// A box, from two of its corners.
type Bar = [Vec3; 2];

/// Middles of the rails. A mesh begins at the origin and extends along +*x* and −*z*.
fn rails() -> impl Iterator<Item = f32> {
    (0..UNITS[0]).map(|n| (n as f32 + 0.5) * PITCH[0])
}

/// A box around the line above `x`, `half` as wide.
fn around(x: f32, half: f32, y: [f32; 2], z: [f32; 2]) -> Bar {
    [Vec3::new(x - half, y[0], z[0]), Vec3::new(x + half, y[1], z[1])]
}

/// What a mill makes, turned as it lies in the joint, for a whole mesh. `y` says how high something is that was so many pairs
/// in front of the back of the block, and which way is up. What was at the bottom in the mill is now in front.
fn lying(cut: Cut, y: impl Fn(f32) -> f32) -> Vec<Bar> {
    let nanometres = Vec3::new(ACROSS, LAYER, ALONG);
    let bars = cut.boxes(FILM, 0..APART * UNITS[0] as i32, 0..FILM).into_iter().map(|bar| {
        let [a, b] = bar.map(|at| Vec3::new(at.x, y(at.z), -at.y) * nanometres.xzy());
        // Only what belongs to the latch: the rest of the block is drawn as part of it.
        let low = Vec3::new(f32::MIN, -SLOT_DEPTH, f32::MIN);
        [a.min(b).max(low), a.max(b).min((-low).with_y(DEEP))]
    });
    bars.filter(|[a, b]| (*b - *a).min_element() > 1e-3).collect()
}

/// Top of the lower block: slots with holes.
fn slots() -> Vec<Bar> {
    lying(Cut::Slots, |pair| pair - WIDE as f32)
}

/// Underside of the upper block: slots without holes, so that it never loses its rails.
fn guides() -> Vec<Bar> {
    lying(Cut::Guides, |pair| WIDE as f32 - pair)
}

/// The rails, with their bolts, midway between the lips of both blocks.
fn bolted_rails() -> Vec<Bar> {
    lying(Cut::Rails, |pair| (FOOT as f32 + 0.5 * TALL as f32) - pair)
}

/// Top of the stop. The fork passes above it.
pub const STOP_AT: f32 = TALL as f32 * 0.5 * ALONG;
/// The front stop spans the ends of the bars. Leave the necks visible below.
pub const STOP_BAND: [f32; 2] = [STOP_AT - THICK as f32 * ALONG, STOP_AT];
/// Length of the ridge and of each jaw along a rail.
pub const BITE: f32 = RIDGE as f32 * LAYER;
/// Lift the jaws clear of the ridge by half a pair.
pub const LIFT: f32 = 1.5 * ALONG;
/// Levels of the crossbar, nm.
pub const CROSSBAR: [f32; 2] = [15.0, 21.0];
/// Ends of the upright stems, measured from the tip along the rail, nm.
pub const STEM: [f32; 2] = [TRAVEL + BITE, TRAVEL + 5.0 * BITE];

/// Pins from the roof hold the outer shoulders. The middle stays
/// clear for the fork. Lift the pins before pushing the rail.
pub fn pins(lift: f32) -> impl Iterator<Item = [Vec3; 2]> {
    rails().flat_map(move |x| {
        [-1.0, 1.0].map(|side| {
            let half = PIN_ROWS as f32 * ACROSS / 2.0;
            let centre = x + side * (HEAD as f32 * ACROSS - half);
            around(centre, half, [STOP_AT + lift, DEEP], [-BITE - PIN_LAYERS as f32 * LAYER, -BITE])
        })
    })
}

fn key(up: f32) -> Vec<Bar> {
    let finger = |x| {
        let width = NECK as f32 * ACROSS;
        let jaw = [STOP_AT, STOP_AT + ALONG];
        let high = jaw[1] + SHANK as f32 * ALONG;
        [
            around(x, width, jaw, [-2.0 * BITE, -BITE]),
            around(x, width, jaw, [0.0, BITE]),
            around(x, width, [jaw[1], high], [-2.0 * BITE, STEM[1]]),
            around(x, width, [high, up], STEM),
        ]
    };
    let out = STEM;
    let bar = [Vec3::new(0.0, up, out[0]), Vec3::new(size()[0], up + (CROSSBAR[1] - CROSSBAR[0]), out[1])];
    rails().flat_map(finger).chain([bar]).collect()
}

/// Diamond in the part of the comb made for one tile, nm³.
pub fn comb_volume() -> f32 {
    key(CROSSBAR[0]).iter().map(|[lo, hi]| (*hi - *lo).element_product()).sum()
}

/// All of these boxes in one mesh.
fn mesh(bars: Vec<Bar>, paint: Paint) -> Mesh {
    let boxes: Vec<Aabb> = bars.into_iter().map(|[min, max]| Aabb { min, max }).collect();
    let mut mesh = Mesh::default();
    boxes.iter().for_each(|&part| mesh.append(&Mesh::cuboid(part, paint, &boxes)));
    mesh
}

/// The parts of a latch, each in one mesh: slots, guides, rails, and a key whose bar is `up` so high.
pub fn parts(up: f32) -> [Mesh; 4] {
    [
        mesh(slots(), Paint::Frame),
        mesh(guides(), Paint::Frame),
        mesh(bolted_rails(), Paint::Mustard),
        mesh(key(up), Paint::Slate),
    ]
}

/// A block with halves of latches in its front, as it comes from a mill, or put together from such blocks.
#[derive(Clone, Copy, Debug)]
pub struct Fitted {
    /// Blocks from mills along each of its edges.
    pub edge: usize,
    /// A complete front from the stock of either cut.
    pub cut: Cut,
    /// The top rear lane supplies backing pieces to the rail hatch.
    pub is_hollow: bool,
}

/// One mill piece and the two sizes of panel assembled for stock.
/// The final face takes whole mill pieces, including at the edges.
pub const FITTED: [Fitted; 6] = {
    use Cut::{Guides, Slots};
    [
        Fitted { edge: 1, cut: Slots, is_hollow: false },
        Fitted { edge: 1, cut: Guides, is_hollow: false },
        Fitted { edge: 3, cut: Slots, is_hollow: false },
        Fitted { edge: 3, cut: Guides, is_hollow: true },
        Fitted { edge: 9, cut: Slots, is_hollow: false },
        Fitted { edge: 9, cut: Guides, is_hollow: false },
    ]
};

impl Fitted {
    /// How deep its slots are, compared with the whole block.
    pub fn deep(&self) -> f32 {
        let depth = if self.cut == Cut::Guides { DEEP } else { SLOT_DEPTH };
        depth / (ALONG * WIDE as f32 * self.edge as f32)
    }
    /// How far it is from one slot to the next, compared with its length.
    pub fn pitch(&self) -> f32 {
        APART as f32 / (LONG as usize * self.edge) as f32
    }

    /// Its diamond, and its rails, as boxes in a cube of size 1 around the origin.
    fn bars(&self) -> [Vec<Bar>; 2] {
        let edge = self.edge as f32;
        let whole = Vec3::new(LONG as f32, FILM as f32, WIDE as f32);
        let front = edge - 1.0;
        let sheet = |cut: Cut, forward: f32| {
            let bars = cut.boxes(FILM, 0..LONG * self.edge as i32, 0..FILM);
            let mut panel = Vec::new();
            for row in 0..self.edge {
                let offset = if cut == Cut::Slots { advance(row) as f32 / whole.y } else { 0.0 };
                let corner = Vec3::new(0.0, row as f32 - offset, front + forward);
                panel.extend(bars.iter().map(|bar| bar.map(|at| (corner + at / whole) / edge - 0.5)));
            }
            panel
        };
        let mut diamond = sheet(self.cut, 0.0);
        let rails =
            if self.cut == Cut::Guides { sheet(Cut::Rails, FORWARD / (WIDE as f32 * ALONG)) } else { vec![] };
        let mut backing = |bottom, top, height| {
            let low = Vec3::new(0.0, 0.0, bottom);
            let high = Vec3::new(edge, height, top);
            diamond.push([low, high].map(|p| p / edge - 0.5));
        };
        if self.is_hollow {
            backing(0.0, 1.0, edge);
            backing(1.0, front, front);
        } else if self.edge > 1 {
            backing(0.0, front, edge);
        }
        [diamond, rails]
    }

    /// A mesh for the block, and one for its rails, if it has any. Both are for a cube of size 1.
    pub fn meshes(&self) -> (Mesh, Option<Mesh>) {
        let [diamond, rails] = self.bars();
        (mesh(diamond, Paint::Block), (!rails.is_empty()).then(|| mesh(rails, Paint::Mustard)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mill_solids_weigh_what_the_stock_counts() {
        let unit = f64::from(ACROSS * LAYER * ALONG) * 1e-27;
        for tall in TALLS {
            let volumes = apm_core::strategy::latch::volumes(tall);
            for (cut, v) in Cut::ALL.into_iter().zip(volumes) {
                let cells = cut
                    .boxes(tall, 0..LONG, 0..tall)
                    .into_iter()
                    .map(|[a, b]| (b - a).element_product())
                    .sum::<f32>();
                assert!((f64::from(cells) * unit / (v * RAILS as f64) - 1.0).abs() < 1e-6);
            }
        }
    }

    /// Layers in the blocks of the car's computer, and in the tallest that a mill can make.
    const TALLS: [usize; 2] = [FILM, crate::mill::LAYERS];

    /// Whether any box of one list runs into one of the other, moved by `shift`.
    fn clash(a: &[Bar], b: &[Bar], shift: Vec3) -> bool {
        const HAIR: f32 = 1e-3;
        let meet = |a: &Bar, b: &Bar| (a[1].min(b[1] + shift) - a[0].max(b[0] + shift)).min_element() > HAIR;
        a.iter().any(|a| b.iter().any(|b| meet(a, b)))
    }

    #[test]
    fn rails_slide_without_touching_the_blocks() {
        for step in 0..=10 {
            let pushed = Vec3::NEG_Z * TRAVEL * step as f32 / 10.0;
            assert!(!clash(&slots(), &bolted_rails(), pushed), "at {pushed}");
            assert!(!clash(&guides(), &bolted_rails(), pushed), "at {pushed}");
        }
        assert!(!clash(&slots(), &guides(), Vec3::ZERO));
    }

    /// This is how a block gets its rails: they slide in from the end, along the slots.
    #[test]
    fn rails_can_be_slid_in_from_the_end() {
        let (steps, long) = (200, size()[1]);
        let out = |step: i32| Vec3::Z * long * step as f32 / steps as f32;
        assert!((0..=steps).all(|step| !clash(&guides(), &bolted_rails(), out(step))));
        let gone = bolted_rails().iter().all(|bar| bar[0].z + out(steps).z >= -1e-3);
        assert!(gone, "that far out, nothing of them is left in the block");
        // They fit as they come out of their own mill, if they are only moved.
        let set = |cut: Cut, tall: usize, forward: f32| -> Vec<Bar> {
            let nanometres = Vec3::new(ACROSS, LAYER, ALONG);
            let bars = cut.boxes(tall, 0..LONG, 0..tall).into_iter();
            bars.map(|bar| bar.map(|at| at * nanometres + Vec3::Z * forward)).collect()
        };
        for tall in TALLS {
            assert!(!clash(&set(Cut::Guides, tall, 0.0), &set(Cut::Rails, tall, FORWARD), Vec3::ZERO));
            assert!(clash(&set(Cut::Guides, tall, 0.0), &set(Cut::Rails, tall, FORWARD - DEEP), Vec3::ZERO));
        }
    }

    /// Nothing is laid over an edge, or over a hole: every pair stands on two rows of atoms, and every half row on one.
    #[test]
    fn everything_grows_on_something() {
        // In every other layer, rows are in the middle between those of the one below.
        let row = |n: i32, layer: usize| n as f32 + if layer.is_multiple_of(2) { 0.5 } else { 0.0 };
        for (tall, cut) in TALLS.into_iter().flat_map(|tall| Cut::ALL.map(|cut| (tall, cut))) {
            let mut laid = 0;
            for (layer, pair) in (1..tall).flat_map(|layer| (0..WIDE).map(move |pair| (layer, pair))) {
                let is_there = |at: f32| cut.keeps(tall, at, pair, layer - 1);
                let is_wall =
                    |at: f32| at.fract() == 0.0 && cut.closes(tall, at as i32, pair, layer - 1).is_some();
                for at in (0..LONG).map(|n| row(n, layer)).filter(|at| cut.keeps(tall, *at, pair, layer)) {
                    let sides = [at - 0.5, at + 0.5];
                    let inside = sides.iter().all(|side| (0.0..=LONG as f32).contains(side));
                    let holds = |side: f32| is_there(side) || is_wall(side) || [0.0, LONG as f32].contains(&side);
                    assert!(!inside || sides.into_iter().all(holds), "{cut:?}: {at} {pair} {layer}");
                    laid += 1;
                }
                // Half a row is only laid in layers whose rows are at whole numbers.
                for at in (0..LONG).filter(|_| layer % 2 == 1) {
                    if let Some(outwards) = cut.closes(tall, at, pair, layer) {
                        assert!(is_there(at as f32 + 0.5 * outwards as f32), "{cut:?}: wall {at} {pair} {layer}");
                    }
                }
            }
            assert!(laid > 30_000, "{cut:?}: {laid}");
        }
    }

    /// Boxes and pairs say the same.
    #[test]
    fn boxes_hold_what_is_laid() {
        for cut in Cut::ALL {
            let boxes = cut.boxes(FILM, 0..LONG, 0..FILM);
            for (layer, pair) in [0, head(FILM) - 1, head(FILM), FILM - 1]
                .into_iter()
                .flat_map(|layer| (0..WIDE).map(move |pair| (layer, pair)))
            {
                for row in 0..LONG {
                    let at = Vec3::new(row as f32 + 0.5, layer as f32 + 0.5, pair as f32 + 0.5);
                    let count = boxes.iter().filter(|[a, b]| at.cmpgt(*a).all() && at.cmplt(*b).all()).count();
                    assert_eq!(count, usize::from(cut.keeps(FILM, at.x, pair, layer)), "{cut:?} {at}");
                }
            }
        }
    }

    #[test]
    fn it_only_opens_once_the_rails_are_pushed() {
        let lifted = |pushed: f32| {
            let path = (1..=20).map(|step| Vec3::new(0.0, 0.2 * step as f32, -pushed));
            path.into_iter().any(|shift| clash(&slots(), &bolted_rails(), shift))
        };
        assert!(lifted(0.0), "every head is caught under a lip");
        assert!(lifted(0.5 * TRAVEL), "half way is not enough");
        assert!(!lifted(TRAVEL), "every head goes through its hole");
        // The upper block never loses its rails.
        assert!(clash(&guides(), &bolted_rails(), Vec3::new(0.0, -1.0, -TRAVEL)));
    }

    #[test]
    fn the_key_reaches_the_rails_and_nothing_else() {
        let cap = (apm_core::strategy::latch::pattern::STOP * 1e9) as f32;
        let stop = [[Vec3::Y * STOP_BAND[0], Vec3::new(size()[0], STOP_BAND[1], cap)]];
        let rail = bolted_rails();
        let fork = key(CROSSBAR[0]);
        let locked: Vec<_> = pins(0.0).collect();
        let open: Vec<_> = pins(LIFT).collect();
        let nudge = Vec3::Z * LAYER;
        assert!(clash(&stop, &rail, nudge));
        assert!(clash(&locked, &rail, -nudge));
        assert!(!clash(&locked, &rail, Vec3::ZERO));
        assert!(!clash(&locked, &fork, Vec3::ZERO));
        for sign in [-1.0, 1.0] {
            assert!(clash(&rail, &fork, sign * nudge));
        }
        for i in 0..=40 {
            let t = i as f32 / 40.0;
            let stroke = -Vec3::Z * TRAVEL * t;
            let leave = Vec3::Y * LIFT * (2.0 * t).min(1.0) + Vec3::Z * (2.0 * t - 1.0).max(0.0) * TRAVEL;
            assert!(!clash(&open, &rail, stroke));
            assert!(!clash(&rail, &fork, leave));
            assert!(!clash(&locked, &fork, leave));
            for fixed in [&stop[..], &guides(), &slots()] {
                assert!(!clash(fixed, &fork, stroke));
                assert!(!clash(fixed, &fork, leave));
            }
        }
    }

    #[test]
    fn each_lip_covers_the_whole_head_and_leaves_a_way_out() {
        let rail = bolted_rails();
        let mut two = slots();
        let next = PITCH[1] - advance(1) as f32 * LAYER;
        two.extend(slots().into_iter().map(|bar| bar.map(|p| p - Vec3::Z * next)));
        let face = apm_core::strategy::latch::Panel::block(
            apm_core::strategy::latch::pattern::COMPUTER,
            apm_core::strategy::latch::FILMED,
        )[1];
        let gap = (face.clearance() * 1e9) as f32;
        let lifted = Vec3::Y * ALONG * 3.0;
        for side in [-1.0, 1.0] {
            let moved = |d| lifted - Vec3::Z * (TRAVEL + side * d);
            assert!(!clash(&two, &rail, moved(gap)));
            assert!(clash(&two, &rail, moved(gap + LAYER)));
        }
        for i in 0..2 {
            let start = advance(i);
            let end = head(FILM) + OFFSET - start;
            assert!(end >= head(FILM));
            assert!(clash(&slots(), &rail, lifted - Vec3::Z * (start as f32 * LAYER)));
        }
    }

    /// Few enough triangles to cover a whole face with.
    #[test]
    fn meshes_are_light() {
        let triangles = parts(12.0).map(|mesh| mesh.indices.len() / 3);
        assert!(triangles.iter().all(|&count| count < 2500), "{triangles:?}");
    }

    /// Wherever a block goes, it keeps its slots: a large one is the sum of those that it is made of.
    #[test]
    fn blocks_keep_what_the_mills_gave_them() {
        let volume = |bars: &[Bar]| bars.iter().map(|[a, b]| f64::from((*b - *a).element_product())).sum::<f64>();
        for kind in FITTED {
            let [diamond, rails] = kind.bars();
            let [tile, bar] = FITTED[usize::from(kind.cut == Cut::Guides)].bars();
            let n = kind.edge as f64;
            let back = n * n * (n - 1.0) - if kind.is_hollow { n } else { 0.0 };
            assert!((volume(&diamond) * n.powi(3) - back - n * n * volume(&tile)).abs() < 1e-3);
            assert!((volume(&rails) * n.powi(3) - n * n * volume(&bar)).abs() < 1e-3);
            assert!(!clash(&diamond, &rails, Vec3::ZERO));
            let is_inside = |at: Vec3| at.abs().max_element() < 0.5 + 1e-5;
            assert!(diamond.iter().flatten().all(|at| is_inside(*at)), "{kind:?}");
        }
    }

    #[test]
    fn slotted_blocks_are_light_enough_to_draw() {
        for kind in FITTED {
            let (block, rails) = kind.meshes();
            let triangles = [Some(block), rails].map(|mesh| mesh.map_or(0, |mesh| mesh.indices.len() / 3));
            assert!(triangles[0] + triangles[1] < 500 * kind.edge.pow(2), "{triangles:?}");
        }
    }
}
