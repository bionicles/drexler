//! Draws the factory from the test bench: `shot key=value…`. Lists make a contact sheet, e.g.
//! `shot cycles=0.2,0.5,0.8 zoom=0,1 dark=1 style=studio size=1280x720`.

use std::{collections::HashMap, path::Path, time::Instant};

use apm_render::{Quality, STYLES};
use apm_scene::{
    Camera, Frame,
    factory::{Eye, Factory, Moment, Site},
};
use apm_tools::{Picture, Studio, load_library};
use glam::{Mat3A, Vec2, Vec3};

fn main() {
    let args: HashMap<String, String> = std::env::args()
        .skip(1)
        .filter_map(|arg| arg.split_once('=').map(|(key, value)| (key.to_owned(), value.to_owned())))
        .collect();
    let list = |key: &str, default: &str| -> Vec<f64> {
        let text = args.get(key).map_or(default, String::as_str);
        text.split(',').map(|n| n.parse().unwrap_or_else(|_| panic!("{key}: not a number: {n}"))).collect()
    };
    let text = |key: &str, default: &str| args.get(key).map_or(default, String::as_str).to_owned();

    let size = text("size", "1280x720");
    let (width, height) = size.split_once('x').expect("size=WxH");
    let size = (width.parse().expect("width"), height.parse().expect("height"));
    let library = load_library();
    let mut studio =
        Studio::new(&library.assets, size, Quality { scale: list("scale", "2")[0] as f32, ..Default::default() });
    let style = text("style", "gouache");
    studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
    studio.renderer.darkness = list("dark", "0")[0] as f32;

    let factory = Factory::default();
    let (eye, look, fov) = (list("eye", "0.55,0.32,1.75"), list("look", "-0.12,-0.02,0"), list("fov", "40")[0]);
    let vec = |v: &[f64]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
    let (eye, look) = (vec(&eye), vec(&look));

    let mut pictures = Vec::new();
    for &zoom in &list("zoom", "0") {
        for &cycles in &list("cycles", "0.5") {
            let forward = (look - eye).normalize();
            let camera = Camera::looking(forward, (fov as f32).to_radians(), (look - eye).length());
            let mut frame = Frame { camera, ..Default::default() };
            let tan = (0.5 * camera.fov_y).tan();
            let right = forward.cross(Vec3::Y).normalize();
            let view = Eye {
                axes: Mat3A::from_cols(right.into(), right.cross(forward).into(), forward.into()),
                tan_half: Vec2::new(tan * size.0 as f32 / size.1 as f32, tan),
                height: size.1 as f32,
            };
            let clock = Instant::now();
            let moment = Moment { cycles, orders: i64::MAX, stages: 14, zoom, site: Site::default(), eye };
            factory.draw(&library.kits, 0, &moment, view, &mut frame);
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
            if args.contains_key("profile") {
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
    let path = text("out", "out/shot.png");
    Picture::sheet(&pictures, columns).save(Path::new(&path)).expect("write");
    println!("wrote {path} with {}", studio.adapter);
}
