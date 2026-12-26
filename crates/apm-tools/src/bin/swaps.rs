//! Plays the tour and looks for things that turn into others, which no real things do:
//! `swaps [size=1280x720] [from=0] [to=…] [step=0.033] [least=60] [show=4] [all=]`. Needs no graphics.
//!
//! Where one machine hands something on to the next, one thing goes and another takes its place. Nobody should notice: it has
//! to be as large as the one before, and of the same colour. Things that are less than `least` pixels across, near the edge of
//! the picture or half lost in haze are left out.
//!
//! With `all=1`, it also lists what comes out of nothing or vanishes, unless several things become one, or one several. There
//! is a lot of that, for most of it happens behind something, where nobody can see it.

use std::collections::{BTreeMap, HashMap, HashSet};

use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, load_library, names::names};
use glam::Vec3;

/// By how much two things may differ in size.
const TOLERANCE: f32 = 0.05;
/// How much of both things has to be in the same place for one to be what becomes of the other.
const SHARED: f32 = 0.3;
/// What is further out in the picture may have come from the side, or leave that way.
const MARGIN: f32 = 0.85;

/// A thing in the picture: all that has the same tag.
#[derive(Clone, Copy)]
struct Thing {
    low: Vec3,
    high: Vec3,
    /// The largest of its parts: how large that is, its mesh and its colour.
    main: (f32, usize, u32),
    pixels: f32,
    at: [f32; 2],
    is_clear: bool,
}

impl Thing {
    fn size(&self) -> Vec3 {
        self.high - self.low
    }
    fn holds(&self, point: Vec3) -> bool {
        point.cmpge(self.low).all() && point.cmple(self.high).all()
    }
    /// How much of what either of the two takes up they share.
    fn shares(&self, other: &Self) -> f32 {
        let volume = |low: Vec3, high: Vec3| (high - low).max(Vec3::ZERO).element_product();
        let both = volume(self.low.max(other.low), self.high.min(other.high));
        both / (volume(self.low, self.high) + volume(other.low, other.high) - both).max(f32::MIN_POSITIVE)
    }
}

fn main() {
    let args = Args::read();
    let size = args.size("1280x720");
    let library = load_library();
    let bounds: Vec<[Vec3; 2]> = library
        .assets
        .meshes
        .iter()
        .map(|asset| {
            let points = asset.mesh.vertices.iter().map(|vertex| Vec3::from(vertex.position));
            points.fold([Vec3::MAX, Vec3::MIN], |[low, high], at| [low.min(at), high.max(at)])
        })
        .collect();
    let colours: Vec<u32> =
        library.assets.meshes.iter().map(|asset| u32::from(asset.mesh.vertices[0].paint[0])).collect();
    let names = names(&library);
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
    let (from, step) = (args.number("from", 0.0), args.number("step", 1.0 / 30.0));
    let to = args.number("to", director.timeline().duration);
    let least = args.number("least", 60.0);
    let lists_all = args.get("all").is_some();

    let mut frame = Frame::default();
    let mut before: HashMap<u32, Thing> = HashMap::new();
    let mut found: BTreeMap<String, Vec<(f32, f32, [f32; 2])>> = BTreeMap::new();
    let steps = ((to - from) / step) as usize;
    for t in (0..=steps).map(|n| from + n as f32 * step) {
        director.compose(t, &view, &Orbit::default(), &mut frame);
        let now = things(&frame, &bounds, &colours, size);
        let moved = follow(&before, &now);
        let is_clear = |thing: &Thing| thing.is_clear && thing.pixels >= least;
        let mut report =
            |what: String, thing: &Thing| found.entry(what).or_default().push((t, thing.pixels, thing.at));
        let gone: Vec<&Thing> =
            moved.iter().filter(|(tag, _)| !now.contains_key(tag)).map(|(_, thing)| thing).collect();
        let new: Vec<&Thing> =
            now.iter().filter(|(tag, _)| !before.contains_key(tag)).map(|(_, thing)| thing).collect();
        let is_there = before.len() > 3 && frame.veil < 0.5;
        let mut taken = HashSet::new();
        for old in gone.iter().filter(|_| is_there) {
            let next = new.iter().enumerate().map(|(n, thing)| (n, old.shares(thing)));
            let next = next.max_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, share)| *share > SHARED);
            let label = |thing: &Thing| format!("{} in {}", names[thing.main.1], thing.main.2);
            if let Some((n, _)) = next {
                taken.insert(n);
                let change = (new[n].size() / old.size()).map(f32::ln).abs().max_element();
                if is_clear(old) && is_clear(new[n]) {
                    if old.main.2 != new[n].main.2 {
                        report(format!("{} becomes {}", label(old), label(new[n])), old);
                    } else if change > TOLERANCE {
                        report(format!("{} becomes {}, other size", label(old), label(new[n])), old);
                    }
                }
            } else if lists_all
                && is_clear(old)
                && !new.iter().any(|thing| thing.holds(0.5 * (old.low + old.high)))
            {
                report(format!("{} vanishes", label(old)), old);
            }
        }
        let come = new.iter().enumerate().filter(|(n, thing)| {
            let holds = |a: &Thing, b: &Thing| a.holds(0.5 * (b.low + b.high));
            let is_part = || gone.iter().any(|old| holds(old, thing) || holds(thing, old));
            lists_all && is_there && !taken.contains(n) && is_clear(thing) && !is_part()
        });
        for (_, thing) in come {
            report(format!("{} in {} comes out of nothing", names[thing.main.1], thing.main.2), thing);
        }
        before = now;
    }

    let mut kinds: Vec<_> = found.into_iter().collect();
    let largest = |seen: &[(f32, f32, [f32; 2])]| seen.iter().map(|(_, pixels, _)| *pixels).fold(0.0, f32::max);
    kinds.sort_by(|a, b| largest(&b.1).total_cmp(&largest(&a.1)));
    let show = args.number("show", 4.0) as usize;
    for (what, seen) in &mut kinds {
        println!("{what}: {} times", seen.len());
        seen.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (t, pixels, [x, y]) in seen.iter().take(show) {
            println!("  {t:7.2} s, {pixels:.0} pixels, at {x:.2}, {y:.2}");
        }
    }
    println!("{} kinds in {} moments", kinds.len(), steps + 1);
}

/// Everything in front of the eye, by its tag.
fn things(frame: &Frame, bounds: &[[Vec3; 2]], colours: &[u32], size: (u32, u32)) -> HashMap<u32, Thing> {
    let tan = (0.5 * frame.camera.fov_y).tan();
    let aspect = size.0 as f32 / size.1 as f32;
    let mut things: HashMap<u32, Thing> = HashMap::new();
    for (mesh, instances) in frame.meshes.iter().enumerate() {
        let [from, to] = bounds[mesh];
        for instance in instances {
            let column = |i: usize| Vec3::from(instance.rows.map(|row| row[i]));
            let middle = column(3) + [0, 1, 2].map(|i| column(i) * 0.5 * (from + to)[i]).into_iter().sum::<Vec3>();
            let half: Vec3 = [0, 1, 2].map(|i| column(i).abs() * 0.5 * (to - from)[i]).into_iter().sum();
            let seen = frame.camera.rotation * middle;
            let depth = (-seen.z).max(1e-6);
            let across = [seen.x / depth / tan / aspect, seen.y / depth / tan];
            let own = instance.paint & 0xff;
            let thing = Thing {
                low: middle - half,
                high: middle + half,
                main: (half.element_product(), mesh, if own == 0xff { colours[mesh] } else { own }),
                pixels: half.max_element() / depth.max(half.max_element()) / tan * size.1 as f32,
                at: [0.5 + 0.5 * across[0], 0.5 - 0.5 * across[1]],
                is_clear: seen.z < 0.0
                    && across.iter().all(|at| at.abs() < MARGIN)
                    && instance.dissolved().abs() < 0.5,
            };
            things
                .entry(instance.paint >> 8)
                .and_modify(|whole| {
                    let main = if thing.main.0 > whole.main.0 { thing } else { *whole };
                    *whole = Thing { low: whole.low.min(thing.low), high: whole.high.max(thing.high), ..main };
                })
                .or_insert(thing);
        }
    }
    things
}

/// Where things would be now if only the camera had moved since. Most of them do not move by themselves.
fn follow(before: &HashMap<u32, Thing>, now: &HashMap<u32, Thing>) -> HashMap<u32, Thing> {
    let same: Vec<(&Thing, &Thing)> = before.iter().filter_map(|(tag, a)| Some((a, now.get(tag)?))).collect();
    let middle = |mut numbers: Vec<f32>| {
        numbers.sort_unstable_by(f32::total_cmp);
        numbers.get(numbers.len() / 2).copied()
    };
    let zoom = middle(same.iter().map(|(a, b)| b.size().y / a.size().y.max(1e-9)).collect()).unwrap_or(1.0);
    let shift = [0, 1, 2].map(|axis| {
        middle(same.iter().map(|(a, b)| 0.5 * (b.low + b.high - zoom * (a.low + a.high))[axis]).collect())
            .unwrap_or(0.0)
    });
    let shift = Vec3::from(shift);
    let moved = |thing: &Thing| Thing { low: thing.low * zoom + shift, high: thing.high * zoom + shift, ..*thing };
    before.iter().map(|(tag, thing)| (*tag, moved(thing))).collect()
}
