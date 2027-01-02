//! Draws the factory from the test bench: `shot key=value…`. Lists make a contact sheet, e.g.
//! `shot cycles=0.2,0.5,0.8 zoom=0,1 product=3 method=line dark=1 style=studio size=1280x720`.

use std::{path::Path, time::Instant};

use apm_core::{Factory as Model, Method};
use apm_geom::Paint;
use apm_render::{Quality, STYLES};
use apm_scene::{
    Camera, Frame,
    factory::{Eye, Factory, Moment, Site},
};
use apm_tools::{Args, Picture, Studio, load_library};
use glam::Vec3;

fn main() {
    let args = Args::read();
    let list = |key: &str, default: &str| -> Vec<f64> {
        let text = args.get(key).unwrap_or(default);
        text.split(',').map(|n| n.parse().unwrap_or_else(|_| panic!("{key}: not a number: {n}"))).collect()
    };
    let size = args.size("1280x720");
    let library = load_library();
    let mut studio =
        Studio::new(&library.assets, size, Quality { scale: list("scale", "2")[0] as f32, ..Default::default() });
    let style = args.get("style").unwrap_or("gouache");
    studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
    studio.renderer.darkness = list("dark", "0")[0] as f32;

    let factory =
        Factory::new(if args.get("method") == Some("line") { Method::Line } else { Method::Arms }).with_works(14);
    let (eye, look, fov) = (list("eye", "0.55,0.32,1.75"), list("look", "-0.12,-0.02,0"), list("fov", "40")[0]);
    let vec = |v: &[f64]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
    let (eye, look) = (vec(&eye), vec(&look));

    let product = list("product", "0")[0] as usize;
    let mut pictures = Vec::new();
    for &zoom in &list("zoom", "0") {
        for &cycles in &list("cycles", "0.5") {
            // Use cycles as viewing angles in degrees for a turntable sheet.
            if args.get("body").is_some() {
                use apm_scene::{
                    Instance,
                    shot::{Orbit, Shot, Viewport},
                };
                let car = &library.kits.products[product];
                let view = Viewport::new(size, 1., [0.; 2], 1.);
                let shot = Shot::new(Vec3::Y * car.size.y * 0.5, car.size * 0.51, [cycles as f32; 2], [14.; 2]);
                let (eye, mut camera, _) = shot.frame(&view, &Orbit::default());
                camera.near = 0.01 * camera.focus;
                let mut frame = Frame { camera, nanometres: car.chamber * 1e9, veil: 0., ..Default::default() };
                let mesh = car.body_mesh();
                frame.draw(mesh, Instance::new(glam::Affine3A::from_translation(-eye)).seams(0.).tag(mesh.0));
                pictures.push(studio.draw(&frame));
                continue;
            }
            if args.get("service").is_some() {
                let view = apm_scene::shot::Viewport::new(size, 1., [0.; 2], 1.);
                let mut frame = Frame::default();
                let orbit = apm_scene::shot::Orbit { distance: 3f32.powf(-zoom as f32), ..Default::default() };
                library.kits.products[product].show_service(
                    &library.kits,
                    cycles as f32,
                    &view,
                    &orbit,
                    &mut frame,
                );
                pictures.push(studio.draw(&frame));
                continue;
            }
            // Parts of a product can be hollow, and what would make them is idle. Wait until that is over.
            let car = &library.kits.products[product];
            let busy = {
                let depth = (zoom as u32).min(16);
                factory.next_busy(
                    car,
                    (i64::MAX, false),
                    cycles,
                    depth.saturating_sub(2).max(1)..=depth,
                    1e-4,
                    (zoom > 13.5).then_some(Paint::Skin),
                )
            };
            println!("{}", if busy.is_some() { "busy" } else { "idle" });
            let cycles = busy.unwrap_or(cycles);
            let forward = (look - eye).normalize();
            let camera = Camera::looking(forward, (fov as f32).to_radians(), (look - eye).length());
            let nanometres = (Model::demo().chamber[0] * 1e9 * 3f64.powf(-zoom)) as f32;
            let mut frame = Frame { camera, nanometres, ..Default::default() };
            let view = Eye::new(&camera, size.0 as f32 / size.1 as f32, size.1 as f32, 1.0);
            let clock = Instant::now();
            let moment = Moment {
                cycles,
                orders: i64::MAX,
                collected: i64::MIN,
                has_platform: true,
                time: cycles,
                stages: 14,
                zoom,
                site: Site::default(),
                eye,
                about: None,
                heat: 0.0,
                blur: 0.0,
                worn: None,
                way: factory.way(),
            };
            factory.draw(&library.kits, product, &moment, view, &mut frame);
            let drawn: usize = frame
                .meshes
                .iter()
                .zip(&library.assets.meshes)
                .map(|(instances, asset)| instances.len() * asset.mesh.indices.len() / 3)
                .sum();
            println!(
                "zoom {zoom} cycles {cycles}: {} instances, {drawn} triangles, {:.2?} to compose",
                frame.instance_count(),
                clock.elapsed()
            );
            if args.get("profile").is_some() {
                let mut cost: Vec<_> = frame
                    .meshes
                    .iter()
                    .zip(&library.assets.meshes)
                    .enumerate()
                    .map(|(id, (list, asset))| (list.len() * asset.mesh.indices.len() / 3, list.len(), id))
                    .collect();
                cost.sort_unstable_by(|a, b| b.cmp(a));
                for (triangles, count, id) in cost.into_iter().take(14) {
                    println!("  mesh {id}: {count} × {} = {triangles}", triangles / count.max(1));
                }
            }
            pictures.push(studio.draw(&frame));
        }
    }
    let columns = args.get("columns").and_then(|c| c.parse().ok()).unwrap_or(2);
    let path = args.get("out").unwrap_or("out/shot.png");
    Picture::sheet(&pictures, columns).save(Path::new(&path)).expect("write");
    println!("wrote {path} with {}", studio.adapter);
}
