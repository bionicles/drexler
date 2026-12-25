//! Plays the tour into standard output, picture after picture, as raw RGB:
//! `film [from=0] [to=end] [fps=30] [size=1280x720] [below=0] [dark=0] [share=1]`.
//!
//! With `workshop=0`, `1` or `2`, it plays free play instead, with that design (see `workshop::DESIGNS`).
//!
//! `web/film.ts` turns that into a video with voice and captions. `below` is the part of the picture that the
//! captions cover, and `share` the part of the graphics card's time it may take.

use std::io::{BufWriter, Write, stdout};

use apm_render::{Quality, STYLES};
use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
    workshop::{DESIGNS, Workshop},
};
use apm_tools::{Args, Pace, Studio, load_library};

fn main() -> std::io::Result<()> {
    let args = Args::read();
    let size = args.size("1280x720");
    let library = load_library();
    let mut studio = Studio::new(&library.assets, size, Quality { scale: 1.5, ..Default::default() });
    studio.renderer.darkness = args.number("dark", 0.0);
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0, args.number("below", 0.0)], 1.0);
    let mut pace = Pace::new(args.number("share", 1.0));
    let (from, to) = (args.number("from", 0.0), args.number("to", director.timeline().duration));
    let step = 1.0 / args.number("fps", 30.0);

    let design = args.get("workshop").map(|index| DESIGNS[index.parse::<usize>().expect("0, 1 or 2")]);
    let mut workshop = Workshop::default();

    let mut film = BufWriter::new(stdout().lock());
    let mut frame = Frame::default();
    for index in 0..((to - from) / step).round() as usize {
        let orbit = Orbit::default();
        let status = match design {
            Some(methods) => {
                workshop.compose(director.kits(), 0, methods, f64::from(step), 0.0, &view, &orbit, &mut frame)
            }
            None => director.compose(from + index as f32 * step, &view, &orbit, &mut frame),
        };
        let style = status.style.unwrap_or("gouache");
        studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
        film.write_all(&pace.work(|| studio.draw(&frame)).rgb)?;
    }
    film.flush()
}
