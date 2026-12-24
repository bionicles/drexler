//! Lists what is heaviest to draw at some moments of the tour: `heavy t=150,180 [size=1440x900] [density=1] [effort=1] [top=6]`.
use std::time::Instant;

use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, load_library};

fn main() {
    let args = Args::read();
    let view =
        Viewport::new(args.size("1440x900"), args.number("density", 1.0), [0.0, 0.0], args.number("effort", 1.0));
    let library = load_library();
    let director = Director::new(library.kits.clone());
    let mut frame = Frame::default();
    for t in args.get("t").unwrap_or("150,180,205,250").split(',').map(|t| t.parse::<f32>().expect("seconds")) {
        // Once to warm up, and then the best of a few.
        let time = (0..12)
            .map(|_| {
                let clock = Instant::now();
                director.compose(t, &view, &Orbit::default(), &mut frame);
                clock.elapsed()
            })
            .min()
            .expect("composed");
        let mut meshes: Vec<_> = (0..)
            .zip(&frame.meshes)
            .zip(&library.assets.meshes)
            .map(|((mesh, copies), asset): ((usize, _), _)| {
                let triangles = asset.mesh.indices.len() / 3;
                (copies.len() * triangles, copies.len(), triangles, mesh)
            })
            .collect();
        meshes.sort_by(|a, b| b.cmp(a));
        let triangles: usize = meshes.iter().map(|(all, ..)| all).sum();
        let copies: usize = meshes.iter().map(|(_, copies, ..)| copies).sum();
        println!(
            "{t} s: {time:.2?}, {copies} copies, {triangles} triangles, {} atoms",
            frame.atom_instances.len()
        );
        for (all, copies, triangles, mesh) in meshes.iter().take(args.number("top", 6.0) as usize) {
            println!("  mesh {mesh}: {copies} × {triangles} = {all}");
        }
    }
}
