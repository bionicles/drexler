//! Hunts for visual defects by playing the tour and watching for sudden changes.
//!
//! `defects [from=0] [to=end] [fps=30] [size=640x360] [worst=12]`
//!
//! Smooth motion changes the picture by similar amounts from frame to frame. A pop (a level-of-detail
//! switch, a part that vanishes, a clock that jumps) stands out as one frame that differs from the last
//! far more than its neighbours do. The worst offenders are listed and saved as before/after/difference.

use std::{collections::HashMap, path::Path};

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
    let number = |key: &str, default: f32| args.get(key).map_or(default, |n| n.parse().expect("a number"));
    let (width, height) = args.get("size").map_or("640x360", String::as_str).split_once('x').expect("size=WxH");
    let size: (u32, u32) = (width.parse().expect("width"), height.parse().expect("height"));

    let library = load_library();
    let mut studio = Studio::new(&library.assets, size, Quality { scale: 2.0, ..Default::default() });
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0; 2], 1.0);
    let (from, to) = (number("from", 0.0), number("to", director.timeline().duration));
    let step = 1.0 / number("fps", 30.0);
    let mut frame = Frame::default();
    let mut shoot = |t: f32| {
        let status = director.compose(t, &view, &Orbit::default(), &mut frame);
        // Thermal motion is meant to be busy; freeze it so that it does not hide anything.
        frame.jiggle_clock = 0.0;
        let style = status.style.unwrap_or("gouache");
        studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
        studio.draw(&frame)
    };

    let count = ((to - from) / step) as usize;
    let mut before = shoot(from);
    let mut changes = Vec::with_capacity(count);
    for index in 1..=count {
        let picture = shoot(from + index as f32 * step);
        changes.push(before.largest_tile_change(&picture));
        before = picture;
    }

    // Compare each step with the typical change around it.
    let mut suspects: Vec<(f32, usize)> = (0..changes.len())
        .map(|i| {
            let mut around: Vec<f32> =
                changes[i.saturating_sub(6)..(i + 7).min(changes.len())].iter().map(|c| c.0).collect();
            around.sort_by(f32::total_cmp);
            (changes[i].0 - 1.8 * around[around.len() / 2], i)
        })
        .collect();
    suspects.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<usize> = Vec::new();
    for (excess, index) in suspects {
        if excess > 6.0
            && kept.iter().all(|k| k.abs_diff(index) > 8)
            && kept.len() < number("worst", 12.0) as usize
        {
            println!(
                "{:7.2} s  change {:5.1} (typical nearby {:5.1}) at tile {:?}",
                from + index as f32 * step,
                changes[index].0,
                (changes[index].0 - excess) / 1.8,
                changes[index].1
            );
            kept.push(index);
        }
    }
    let sheets: Vec<Picture> = kept
        .iter()
        .flat_map(|&index| {
            let (a, b) = (shoot(from + index as f32 * step), shoot(from + (index + 1) as f32 * step));
            let difference = a.contrast(&b);
            [a, b, difference]
        })
        .collect();
    if sheets.is_empty() {
        println!("no sudden changes in {count} steps");
    } else {
        Picture::sheet(&sheets, 3).save(Path::new("out/defects.png")).expect("write");
        println!("wrote out/defects.png");
    }
}
