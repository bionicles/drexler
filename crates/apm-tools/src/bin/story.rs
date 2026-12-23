//! Draws the guided tour: `story t=30,60,90 [size=1280x720] [dark=1] [style=…] [columns=3] [out=…]`.
//! `t` also takes ranges: `t=60..100/8` is eight moments between 60 s and 100 s.

use std::{collections::HashMap, path::Path, time::Instant};

use apm_render::{Quality, STYLES};
use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Picture, Studio, load_library};

fn main() {
    let args: HashMap<String, String> = std::env::args()
        .skip(1)
        .filter_map(|arg| arg.split_once('=').map(|(key, value)| (key.to_owned(), value.to_owned())))
        .collect();
    let text = |key: &str, default: &str| args.get(key).map_or(default, String::as_str).to_owned();
    let number = |key: &str, default: f32| args.get(key).map_or(default, |n| n.parse().expect("a number"));

    let size = text("size", "1280x720");
    let (width, height) = size.split_once('x').expect("size=WxH");
    let size: (u32, u32) = (width.parse().expect("width"), height.parse().expect("height"));
    let view = Viewport::new(
        size,
        number("density", 1.0),
        [number("above", 0.0), number("below", 0.0)],
        number("effort", 1.0),
    );
    let orbit = Orbit { yaw: number("yaw", 0.0), pitch: number("pitch", 0.0), distance: number("distance", 1.0) };

    let library = load_library();
    let mut studio =
        Studio::new(&library.assets, size, Quality { scale: number("scale", 2.0), ..Default::default() });
    studio.renderer.darkness = number("dark", 0.0);
    studio.renderer.density = number("density", 1.0);
    let director = Director::new(library.kits.clone());
    let mut frame = Frame::default();
    let pictures: Vec<Picture> = moments(&text("t", "30"))
        .into_iter()
        .map(|t| {
            let clock = Instant::now();
            let status = director.compose(t, &view, &orbit, &mut frame);
            let composed = clock.elapsed();
            let triangles: usize = frame
                .meshes
                .iter()
                .zip(&library.assets.meshes)
                .map(|(instances, asset)| instances.len() * asset.mesh.indices.len() / 3)
                .sum();
            println!(
                "{t:6.1} s  {:<16} {:9.2e} m  clock {:8.1e}  {:6} instances {triangles:8} triangles  {composed:.2?}",
                status.place, status.view_width, status.clock, frame.instance_count()
            );
            let style = args.get("style").map(String::as_str).or(status.style).unwrap_or("gouache");
            studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
            studio.draw(&frame)
        })
        .collect();
    let path = text("out", "out/story.png");
    Picture::sheet(&pictures, number("columns", 3.0) as usize).save(Path::new(&path)).expect("write");
    println!("wrote {path}");
}

fn moments(list: &str) -> Vec<f32> {
    list.split(',')
        .flat_map(|item| match item.split_once("..") {
            Some((from, rest)) => {
                let (to, count) = rest.split_once('/').expect("from..to/count");
                let (from, to): (f32, f32) = (from.parse().expect("from"), to.parse().expect("to"));
                let count: usize = count.parse().expect("count");
                (0..count).map(|i| from + (to - from) * i as f32 / (count.max(2) - 1) as f32).collect()
            }
            None => vec![item.parse().expect("a time in seconds")],
        })
        .collect()
}
