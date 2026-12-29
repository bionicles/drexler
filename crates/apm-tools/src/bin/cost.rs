//! What each picture of the tour costs a phone: `cost [step=0.5] [fineness=1] [effort=1] [top=12] [at=592]`. Needs no
//! graphics.
//!
//! Prints a table of every line of the narration with its most expensive picture: how many atoms and triangles the graphics card
//! has to place, in how many batches, how much has to be sent there, and how long it takes to put the picture together on this
//! computer. Drawing fewer pixels helps with none of these. Then the most expensive moments of all. With `at`, only what takes the
//! most triangles at that moment, and how many pixels wide the middle one of its copies is, and one in ten at most.

use std::time::Instant;

use apm_scene::{
    Assets, Frame, Instance,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, load_library, names::names};
use glam::Vec3;

/// An iPhone held upright.
const PHONE: ((u32, u32), f32) = ((1170, 2532), 3.0);

struct Cost {
    at: f32,
    atoms: usize,
    triangles: usize,
    batches: usize,
    sent: usize,
    milliseconds: f64,
}

impl Cost {
    /// About how much the card has to place: an atom takes four corners, and a mesh is placed once for its shadow and once or
    /// twice to be seen.
    fn corners(&self) -> usize {
        4 * self.atoms + 2 * self.triangles
    }
    fn row(&self, name: &str) -> String {
        let Self { at, atoms, triangles, batches, sent, milliseconds } = self;
        let [atoms, triangles] = [atoms, triangles].map(|&n| n as f64 / 1e3);
        let sent = *sent as f64 / 1024.0;
        format!("{at:7.1} {atoms:9.0}k {triangles:9.0}k {batches:8} {sent:8.0} KiB {milliseconds:7.1} ms  {name}")
    }
}

fn main() {
    let args = Args::read();
    let step = args.number("step", 0.5);
    let library = load_library();
    let called = names(&library);
    let atoms: Vec<usize> = library.assets.atoms.iter().map(Vec::len).collect();
    let triangles: Vec<usize> = library.assets.meshes.iter().map(|asset| asset.mesh.indices.len() / 3).collect();
    let director = Director::new(library.kits);
    let (size, density) = PHONE;
    let view = Viewport::new(size, density, [0.0, 0.0], args.number("effort", 1.0))
        .with_fineness(args.number("fineness", 1.0));

    let mut frame = Frame::default();
    if let Some(at) = args.get("at") {
        director.compose(at.parse().expect("at should be a number"), &view, &Orbit::default(), &mut frame);
        return heaviest(&frame, &library.assets, &called, &view, args.number("top", 12.0) as usize);
    }
    let mut costs: Vec<Cost> = (0..=(director.timeline().duration / step) as usize)
        .map(|n| {
            let at = n as f32 * step;
            let begin = Instant::now();
            director.compose(at, &view, &Orbit::default(), &mut frame);
            let milliseconds = begin.elapsed().as_secs_f64() * 1e3;
            Cost {
                at,
                atoms: frame
                    .atom_draws
                    .iter()
                    .map(|draw| draw.instances.len() * atoms[draw.atoms.0 as usize])
                    .sum(),
                triangles: frame.meshes.iter().zip(&triangles).map(|(copies, each)| copies.len() * each).sum(),
                batches: frame.atom_draws.len() + frame.meshes.iter().filter(|copies| !copies.is_empty()).count(),
                sent: frame.instance_count() * size_of::<Instance>()
                    + frame.atom_updates.iter().map(|(_, moved)| size_of_val(&moved[..])).sum::<usize>(),
                milliseconds,
            }
        })
        .collect();

    println!("   time      atoms  triangles  batches         sent   compose  line");
    for line in director.timeline().chapters.iter().flat_map(|chapter| &chapter.lines) {
        let within = costs.iter().filter(|cost| (line.start..line.end).contains(&cost.at));
        if let Some(worst) = within.max_by_key(|cost| cost.corners()) {
            println!("{}", worst.row(&line.id));
        }
    }
    println!("\nthe most expensive moments");
    costs.sort_by_key(|cost| std::cmp::Reverse(cost.corners()));
    for cost in &costs[..args.number("top", 12.0) as usize] {
        println!("{}", cost.row(""));
    }
}

/// Prints the meshes that take the most triangles, with their number, half-size and how wide their copies look.
fn heaviest(frame: &Frame, assets: &Assets, called: &[String], view: &Viewport, top: usize) {
    let mut rows: Vec<_> = frame.meshes.iter().enumerate().filter(|(_, copies)| !copies.is_empty()).collect();
    let each = |mesh: usize| assets.meshes[mesh].mesh.indices.len() / 3;
    rows.sort_by_key(|(mesh, copies)| std::cmp::Reverse(copies.len() * each(*mesh)));
    println!(
        "   copies  triangles each       all  middle px  widest 10 % from px  in the picture  rows deep  what"
    );
    for (mesh, copies) in rows.into_iter().take(top) {
        let points = assets.meshes[mesh].mesh.vertices.iter().map(|vertex| Vec3::from(vertex.position));
        let size = points.clone().fold(Vec3::MIN, Vec3::max) - points.fold(Vec3::MAX, Vec3::min);
        let tan = (0.5 * frame.camera.fov_y).tan();
        let per_radian = 0.5 * view.height / tan;
        let stretch = |copy: &Instance| {
            Vec3::from([0, 1, 2].map(|axis| Vec3::from(copy.rows.map(|row| row[axis])).length()))
        };
        let is_in = |copy: &&Instance| {
            let (p, radius) = (frame.camera.rotation * copy.at(), 0.5 * (size * stretch(copy)).length());
            let within = |x: f32, tan: f32| x.abs() < -p.z * tan + radius * (1.0 + tan * tan).sqrt();
            within(p.x, tan * view.aspect) && within(p.y, tan)
        };
        let inside: Vec<_> = copies.iter().filter(is_in).collect();
        let mut depths: Vec<_> =
            inside.iter().map(|copy| (copy.at().z / stretch(copy).z).round() as i64).collect();
        depths.sort_unstable();
        depths.dedup();
        let mut widths: Vec<f32> = copies
            .iter()
            .map(|copy| per_radian * (size * stretch(copy)).max_element() / copy.at().length())
            .collect();
        widths.sort_by(f32::total_cmp);
        let [middle, wide] = [widths.len() / 2, widths.len() * 9 / 10].map(|n| widths[n]);
        let (copies, each) = (copies.len(), each(mesh));
        println!(
            "{copies:9} {each:15} {:8}k {middle:10.1} {wide:20.1} {:15} {:10}  {}",
            copies * each / 1000,
            inside.len(),
            depths.len(),
            called[mesh]
        );
    }
}
