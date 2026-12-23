//! Plays the tour and looks for things that grow or shrink, which no real thing does:
//! `rigid [size=1280x720] [from=0] [to=…] [step=0.05] [least=100]`. Needs no graphics.
//!
//! The camera magnifies, so sizes only count relative to most other things in the picture. Whatever is less than
//! `least` pixels across, out of view or lost in haze is left out: chambers unfold from a flat relief while they are
//! smaller than that. Boxes that are cut to fit the picture are left out too, such as walls and floors that go on far
//! beyond it. Lists whatever else changes by more than 2 %. The cloth of the sleeve is meant to: it unfolds.

use std::collections::{BTreeMap, HashMap};

use apm_scene::{
    Frame, Instance,
    frame::MeshId,
    library::{Kits, Library},
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, load_library};
use glam::Vec3;

/// By how much something may change in all.
const TOLERANCE: f32 = 0.02;

/// Something in view.
struct Thing {
    /// Its measures along its own axes.
    size: Vec3,
    /// How large it looks, pixels.
    pixels: f32,
    /// Where it is in the picture, from 0 to 1 in both directions.
    at: [f32; 2],
}

/// What identifies a thing: its mesh and its tag.
type Name = (usize, u32);

/// A change of size that is still going on, or the largest of its kind.
#[derive(Clone)]
struct Change {
    from: f32,
    to: f32,
    /// How much larger or smaller it has become along the axis that changed most, as a logarithm.
    by: f32,
    so_far: Vec3,
    pixels: f32,
    at: [f32; 2],
}

fn main() {
    let args = Args::read();
    let size = args.size("1280x720");
    let library = load_library();
    let mut radii: Vec<f32> = library
        .assets
        .meshes
        .iter()
        .map(|asset| asset.mesh.vertices.iter().map(|v| Vec3::from(v.position).length()).fold(0.0, f32::max))
        .collect();
    // The plain box is what gets cut to fit the picture. Of no size, it is always left out.
    radii[library.kits.mill.slab.0 as usize] = 0.0;
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
    let (from, step) = (args.number("from", 0.0), args.number("step", 0.05));
    let to = args.number("to", director.timeline().duration);
    let least = args.number("least", 100.0);

    let mut frame = Frame::default();
    let mut before = HashMap::new();
    let mut changing: HashMap<Name, Change> = HashMap::new();
    let mut found: BTreeMap<usize, Vec<Change>> = BTreeMap::new();
    let steps = ((to - from) / step) as usize;
    for t in (0..=steps).map(|n| from + n as f32 * step) {
        director.compose(t, &view, &Orbit::default(), &mut frame);
        let now = things(&frame, &radii, size, least);
        // Most things keep their size, so what most sizes do is what the camera does.
        let mut ratios: Vec<f32> = now
            .iter()
            .filter_map(|(name, b)| Some(b.size.x / before.get(name).map(|a: &Thing| a.size.x)?))
            .collect();
        if !ratios.is_empty() && frame.veil < 0.5 {
            let middle = ratios.len() / 2;
            let zoom = *ratios.select_nth_unstable_by(middle, f32::total_cmp).1;
            for (name, b) in &now {
                let Some(a) = before.get(name) else { continue };
                let growth = (b.size / a.size / zoom).map(f32::ln);
                if growth.abs().max_element() > 2e-4 {
                    let change = changing.entry(*name).or_insert(Change {
                        from: t - step,
                        to: t,
                        by: 0.0,
                        so_far: Vec3::ZERO,
                        pixels: 0.0,
                        at: b.at,
                    });
                    change.so_far += growth;
                    change.by = change.by.max(change.so_far.abs().max_element());
                    change.to = t;
                    if b.pixels > change.pixels {
                        (change.pixels, change.at) = (b.pixels, b.at);
                    }
                }
            }
        }
        changing.retain(|name, change| {
            let over = change.to < t || !now.contains_key(name);
            if over && change.by > TOLERANCE {
                found.entry(name.0).or_default().push(change.clone());
            }
            !over
        });
        before = now;
    }

    let names = names(&library);
    for (mesh, changes) in &mut found {
        changes.sort_by(|a, b| (b.pixels * b.by).total_cmp(&(a.pixels * a.by)));
        println!("{}: {} changes", names[*mesh], changes.len());
        for Change { from, to, by, pixels, at: [x, y], .. } in changes.iter().take(4) {
            println!(
                "  {from:7.2}–{to:.2} s by {:.0} %, {pixels:.0} pixels, at {x:.2}, {y:.2}",
                100.0 * by.exp_m1()
            );
        }
    }
    let count: usize = found.values().map(Vec::len).sum();
    println!("{count} changes of size in {} moments", steps + 1);
}

/// What each mesh is.
fn names(library: &Library) -> Vec<String> {
    let mut names: Vec<_> = (0..library.assets.meshes.len()).map(|mesh| format!("mesh {mesh}")).collect();
    let mut name = |mesh: MeshId, what: &str| names[mesh.0 as usize] = format!("{what} ({})", mesh.0);
    let Kits { fixtures: f, arms, sticks, cubes, products, .. } = &library.kits;
    let single = [
        (f.frame, "frame"),
        (f.shutter, "shutter"),
        (f.table, "table"),
        (f.ledge, "ledge"),
        (f.door, "door"),
        (f.dock, "dock"),
        (f.pusher, "pusher"),
        (f.mosaic[0], "mosaic"),
        (f.mosaic[1], "mosaic"),
        (f.shell[0], "shell"),
        (f.shell[1], "shell"),
        (f.press[0], "press"),
        (f.press[1], "pad"),
        (f.sleeve[0], "hoop"),
        (f.sleeve[1], "cloth"),
        (sticks[0], "stick"),
        (sticks[1], "stick"),
    ];
    single.into_iter().for_each(|(mesh, what)| name(mesh, what));
    for arm in arms {
        [arm.foot, arm.turret, arm.upper, arm.fore, arm.hand].into_iter().for_each(|mesh| name(mesh, "arm"));
    }
    for cubes in cubes {
        name(cubes.mixed, "mixed cube");
        name(cubes.plain, "plain cube");
        cubes.cut.into_iter().for_each(|mesh| name(mesh, "cut cube"));
    }
    for product in products {
        for block in product.blocks.iter().flatten() {
            name(block.mesh, &format!("block of the {}", product.id));
            block.parts.iter().flatten().for_each(|part| name(part.mesh, "piece of a block"));
        }
    }
    names
}

/// Everything worth a look, unless two things share a name.
fn things(frame: &Frame, radii: &[f32], size: (u32, u32), least: f32) -> HashMap<Name, Thing> {
    let tan = (0.5 * frame.camera.fov_y).tan();
    let aspect = size.0 as f32 / size.1 as f32;
    let mut things = HashMap::new();
    let mut twice = Vec::new();
    for (mesh, instances) in frame.meshes.iter().enumerate() {
        for thing in instances {
            let Instance { rows, paint, .. } = thing;
            let column = |i: usize| Vec3::new(rows[0][i], rows[1][i], rows[2][i]);
            let measures = Vec3::new(column(0).length(), column(1).length(), column(2).length());
            let seen = frame.camera.rotation * column(3);
            let radius = radii[mesh] * measures.max_element();
            let depth = (-seen.z).max(0.25 * radius);
            let pixels = radius / depth / tan * size.1 as f32;
            let across = seen.x / depth / tan / aspect;
            let up = seen.y / depth / tan;
            if seen.z > 0.0
                || across.abs() > 1.0
                || up.abs() > 1.0
                || pixels < least
                || thing.dissolved().abs() > 0.9
            {
                continue;
            }
            let at = [0.5 + 0.5 * across, 0.5 - 0.5 * up];
            if things.insert((mesh, paint >> 8), Thing { size: measures, pixels, at }).is_some() {
                twice.push((mesh, paint >> 8));
            }
        }
    }
    for name in &twice {
        things.remove(name);
    }
    things
}
