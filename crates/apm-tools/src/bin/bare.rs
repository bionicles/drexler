//! Plays the tour and looks for pictures with nothing in them, such as a wall that fills all of the view:
//! `bare [size=640x360] [from=0] [to=…] [step=0.1] [most=0.92] [share=1]`.
//!
//! A picture is bare if more than `most` of its tiles have only one colour. `share` is the part of the graphics card's time
//! it may take. The program fails if it finds any.

use std::process::ExitCode;

use apm_render::{Quality, STYLES};
use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, Pace, Studio, load_library};

fn main() -> ExitCode {
    let args = Args::read();
    let size = args.size("640x360");
    let library = load_library();
    let mut studio = Studio::new(&library.assets, size, Quality::default());
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0; 2], 1.0);
    let (from, step) = (args.number("from", 0.0), args.number("step", 0.1));
    let to = args.number("to", director.timeline().duration);
    let most = args.number("most", 0.92);
    let mut pace = Pace::new(args.number("share", 1.0));

    let mut frame = Frame::default();
    // Bare stretches: when they begin and end, and how bare they get.
    let mut found: Vec<[f32; 3]> = Vec::new();
    let steps = ((to - from) / step) as usize;
    for t in (0..=steps).map(|n| from + n as f32 * step) {
        let style = director.compose(t, &view, &Orbit::default(), &mut frame).style.unwrap_or("gouache");
        studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
        let bare = pace.work(|| studio.draw(&frame)).bare_share();
        if bare <= most {
            continue;
        }
        match found.last_mut() {
            Some([_, last, barest]) if t - *last < 1.5 * step => (*last, *barest) = (t, barest.max(bare)),
            _ => found.push([t, t, bare]),
        }
    }
    for [from, to, bare] in &found {
        println!("{from:7.2}–{to:.2} s: up to {:.0} % of the picture is bare", 100.0 * bare);
    }
    println!("{} bare stretches in {} pictures", found.len(), steps + 1);
    if found.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
