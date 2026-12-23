//! Hunts for visual defects by playing the tour and looking for jumps in the picture.
//!
//! `defects [from=0] [to=end] [fps=30] [size=640x360] [least=12] [alike=12] [share=1] [out=…]`
//!
//! Drawing is continuous, so a pop (a level-of-detail switch, a part that vanishes, a clock that skips) can only
//! come from what there is to draw. So wherever two moments differ by more than a little motion, the step between
//! them is halved again and again, see [`apm_tools::leaps`]. That takes no drawing at all. What is left at the
//! finest step is a leap, and only there two pictures are drawn, without it and with it, to see if it shows: if any tile changes by at
//! least `least` (mean difference, 0–255), it is a jump.
//!
//! At normal size, changes of 10 cannot be told apart side by side: joints between blocks that move by a fraction of
//! a pixel, when 27 pieces become one. A small chamber that pops up makes 40 or more.
//!
//! Leaps of the same sort look alike. After `alike` of them did not show, the rest of that sort is skipped.
//!
//! `share` is the part of the graphics card's time it may take; it rests in between, to leave the rest to others.
//!
//! The one jump that belongs in the story is a change of drawing style. Those are listed, and are no defects.
//! With any other, the program fails, and saves before, after and difference.

use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    process::ExitCode,
    time::Instant,
};

use apm_render::{Quality, STYLES};
use apm_scene::{
    Frame,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{
    Picture, Studio, TILE,
    leaps::{Judge, Leap, Moment},
    load_library,
};

/// Shortest step, s: a few times what a moment near the end of the tour can be told apart by. Something that
/// crosses a whole tile in a thirtieth of a second moves by a fifth of a pixel in this time.
const FINEST: f32 = 2e-4;
/// Finds the shortest steps between two moments that still contain a leap.
fn search(
    a: &Moment,
    b: &Moment,
    judge: &Judge,
    compose: &impl Fn(f32) -> Moment,
    found: &mut impl FnMut(&Moment, &Moment, Leap),
) {
    let Some(leap) = judge.leap(a, b) else { return };
    if b.t - a.t < FINEST {
        return found(a, b, leap);
    }
    let middle = compose(0.5 * (a.t + b.t));
    search(a, &middle, judge, compose, found);
    search(&middle, b, judge, compose, found);
}

/// A leap that shows.
struct Jump {
    t: f32,
    pictures: [Picture; 2],
    change: f32,
    tile: (u32, u32),
}

fn main() -> ExitCode {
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
    let compose = |t: f32| {
        let mut frame = Frame::default();
        let style = director.compose(t, &view, &Orbit::default(), &mut frame).style.unwrap_or("gouache");
        Moment::new(t, style, frame)
    };
    let rest = 1.0 / number("share", 1.0) - 1.0;
    let mut costs = VecDeque::new();
    let mut draw = |style: &str, frame: &Frame| {
        let clock = Instant::now();
        studio.renderer.set_style(STYLES.iter().position(|s| s.id == style).expect("style"));
        let picture = studio.draw(frame);
        // The quickest of the last few is what a picture costs; the others had to wait for someone else's work.
        costs.push_back(clock.elapsed());
        if costs.len() > 24 {
            costs.pop_front();
        }
        std::thread::sleep(costs.iter().min().expect("not empty").mul_f32(rest));
        picture
    };

    let (from, to) = (number("from", 0.0), number("to", director.timeline().duration));
    let step = 1.0 / number("fps", 30.0);
    let steps = ((to - from) / step) as usize;
    let least = number("least", 12.0);
    // Even from black to white, fewer pixels than this do not change a tile that much.
    let judge = Judge::new(&library.assets, size, least / 255.0 * (TILE * TILE) as f32);
    let alike = number("alike", 12.0) as usize;
    let mut unseen: HashMap<(usize, i32), usize> = HashMap::new();
    let (mut leapt, mut drawn) = (0, 0);
    let mut jumps = Vec::new();
    let mut last = compose(from);
    for index in 1..=steps {
        let next = compose(from + index as f32 * step);
        search(&last, &next, &judge, &compose, &mut |a, b, leap| {
            leapt += 1;
            if a.style != b.style {
                return println!("{:8.3} s  style changes from {} to {}, as scripted", b.t, a.style, b.style);
            }
            let clean = unseen.entry(leap.sort()).or_default();
            if *clean >= alike {
                return;
            }
            drawn += 1;
            let pictures = [draw(a.style, &a.frame), draw(a.style, &judge.leap_alone(a, b))];
            let (change, tile) = pictures[0].largest_tile_change(&pictures[1]);
            if change >= least {
                println!("{:8.3} s  JUMP of {change:.1} at tile {tile:?}", b.t);
                jumps.push(Jump { t: b.t, pictures, change, tile });
            } else {
                *clean += 1;
            }
        });
        last = next;
    }
    println!("{} jumps among {leapt} leaps in {steps} steps, {drawn} of them drawn", jumps.len());
    if jumps.is_empty() {
        return ExitCode::SUCCESS;
    }
    jumps.sort_by(|a, b| b.change.total_cmp(&a.change));
    let rows = jumps.into_iter().take(12).flat_map(|Jump { t, pictures: [a, b], change, tile }| {
        println!("shown: {t:.3} s, {change:.1} at {tile:?}");
        let difference = a.contrast(&b);
        [a, b, difference]
    });
    let path = args.get("out").map_or("out/defects.png", String::as_str);
    Picture::sheet(&rows.collect::<Vec<_>>(), 3).save(Path::new(path)).expect("write");
    println!("wrote {path}");
    ExitCode::FAILURE
}
