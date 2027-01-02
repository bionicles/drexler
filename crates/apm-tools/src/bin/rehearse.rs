//! Goes through the tour once before anyone else sees it: `rehearse [step=0.25]`. Needs no graphics.
//!
//! Draws every moment on a phone and on a wide screen, as filmed and as a viewer may have turned it. One that fails would end
//! the tour for good. No picture may take more than a phone can draw: however few pixels it draws, the card has to place every
//! triangle. Then it looks whether the recordings are shown while the narrator speaks of them: drawn atoms would do in
//! their place, and nobody would notice.

use apm_scene::{
    Assets, Frame, Instance, Library,
    frame::AtomsId,
    shot::{Orbit, Viewport},
    story::Director,
    workshop::{DESIGNS, Workshop},
};
use apm_tools::{Args, load_library, names::names};

const PHONE: ((u32, u32), f32) = ((1170, 2532), 3.0);
const SCREEN: ((u32, u32), f32) = ((1920, 1080), 1.0);

/// Most triangles in one picture on a phone. When rooms outside the picture were drawn too, there were 4.8 million.
const MOST: usize = 2_000_000;

fn main() {
    let step = Args::read().number("step", 0.25);
    let library = load_library();
    let director = &Director::new(library.kits.clone());
    let turned = Orbit { yaw: 0.7, pitch: -0.2, distance: 1.8, ..Orbit::default() };
    let assets = &library.assets;
    std::thread::scope(|scope| {
        for screen in [PHONE, SCREEN] {
            for orbit in [Orbit::default(), turned] {
                scope.spawn(move || play(director, assets, screen, &orbit, step));
            }
        }
    });

    products(&library);
    let [first, second, gap] = &library.kits.rounds[..] else { panic!("the tool goes through three rounds") };
    let corner = [library.kits.corner.atoms];
    for (line, atoms) in
        [("place", &first.atoms[..]), ("order", &second.atoms[..]), ("order", &gap.atoms[..]), ("etch", &corner)]
    {
        assert!(is_shown(director, line, atoms), "the tour never shows its recording during the line {line}");
    }
    let (most, t) = heaviest(director, &library.assets, step);
    println!("the picture at {t} s is the heaviest: {}", heavy(director, &library, t));
    assert!(most < MOST, "it has {most} triangles");
    println!("tour passed, front phone view peaked at {most} triangles");
}

/// Draws all of it, every `step` seconds. Everything in it has to be somewhere.
fn play(director: &Director, assets: &Assets, (size, density): ((u32, u32), f32), orbit: &Orbit, step: f32) {
    let view = Viewport::new(size, density, [0.0, 0.0], 1.0);
    let is_somewhere = |thing: &Instance| thing.rows.as_flattened().iter().all(|x| x.is_finite());
    let mut frame = Frame::default();
    let mut peak = (0, 0.);
    for t in (0..=(director.timeline().duration / step) as usize).map(|n| n as f32 * step) {
        director.compose(t, &view, orbit, &mut frame);
        let count = count_triangles(&frame, assets);
        if count > peak.0 {
            peak = (count, t);
        }
        let mut things = frame.meshes.iter().flatten().chain(&frame.atom_instances);
        assert!(things.all(is_somewhere), "something is nowhere at {t} s on a screen of {size:?}");
    }
    println!("{size:?}, yaw {}: {} triangles at {} s", orbit.yaw, peak.0, peak.1);
    assert!(peak.0 <= MOST, "over budget at {} s", peak.1);
}

fn count_triangles(frame: &Frame, assets: &Assets) -> usize {
    frame.meshes.iter().zip(&assets.meshes).map(|(list, mesh)| list.len() * (mesh.mesh.indices.len() / 3)).sum()
}

/// Exercise both builders, comparison and the service view for every plan.
fn products(library: &Library) {
    let mut frame = Frame::default();
    let kits = &library.kits;
    for (index, product) in kits.products.iter().enumerate() {
        let mut peak = 0;
        for (size, density) in [SCREEN, PHONE] {
            let view = Viewport::new(size, density, [0.; 2], 1.);
            for methods in DESIGNS {
                let stages = Workshop::model(kits, index, methods[0]).stages;
                let steps = if methods.len() > 1 { 1 } else { 2 * stages };
                for step in 0..steps {
                    let mut bench = Workshop::default();
                    let zoom = 0.5 * f64::from(step);
                    for _ in 0..36 {
                        bench.compose(
                            kits,
                            index,
                            methods,
                            3f64.powf(zoom),
                            zoom,
                            &view,
                            &Orbit::default(),
                            &mut frame,
                        );
                        peak = peak.max(count_triangles(&frame, &library.assets));
                    }
                }
            }
            for t in [0., 0.5, 1.] {
                product.show_service(kits, t, &view, &Orbit::default(), &mut frame);
                assert!(frame.instance_count() > 1, "no service parts for {}", product.name);
                peak = peak.max(count_triangles(&frame, &library.assets));
            }
        }
        println!("{}: {peak} triangles", product.name);
        assert!(peak <= MOST, "{} over budget", product.name);
    }
}

/// How many triangles there are in the picture that has the most, on a phone, and when that is.
fn heaviest(director: &Director, assets: &Assets, step: f32) -> (usize, f32) {
    let mut frame = Frame::default();
    let moments = (0..=(director.timeline().duration / step) as usize).map(|n| n as f32 * step);
    let triangles = moments.map(|t| (triangles(director, assets, t, &mut frame).sum(), t));
    triangles.max_by_key(|(most, _)| *most).expect("the tour has pictures")
}

/// Triangles of every mesh in the picture that a phone shows at `t`.
fn triangles<'a>(
    director: &Director,
    assets: &'a Assets,
    t: f32,
    frame: &'a mut Frame,
) -> impl Iterator<Item = usize> + 'a {
    let (size, density) = PHONE;
    director.compose(t, &Viewport::new(size, density, [0.0, 0.0], 1.0), &Orbit::default(), frame);
    let each = assets.meshes.iter().map(|asset| asset.mesh.indices.len() / 3);
    frame.meshes.iter().zip(each).map(|(copies, each)| copies.len() * each)
}

/// What has most of them there.
fn heavy(director: &Director, library: &Library, t: f32) -> String {
    let names = names(library);
    let mut frame = Frame::default();
    let all = triangles(director, &library.assets, t, &mut frame).enumerate();
    let mut all: Vec<_> = all.map(|(mesh, triangles)| (triangles, mesh)).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    let heavy = all.iter().take(12).map(|(triangles, mesh)| format!("{triangles} of {}", names[*mesh]));
    heavy.collect::<Vec<_>>().join(", ")
}

/// Whether any of these recorded atoms move while the narrator says this line.
fn is_shown(director: &Director, line: &str, atoms: &[AtomsId]) -> bool {
    let cues = director.timeline().cues();
    let (size, density) = SCREEN;
    let view = Viewport::new(size, density, [0.0, 0.0], 1.0);
    let mut frame = Frame::default();
    (0..=40).any(|tick| {
        let t = cues.start(line) + (cues.end(line) - cues.start(line)) * tick as f32 / 40.0;
        director.compose(t, &view, &Orbit::default(), &mut frame);
        frame.atom_updates.iter().any(|(updated, _)| atoms.contains(updated))
    })
}
