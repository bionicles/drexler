//! Builds the geometry library and writes it for the web app and the other tools.
//!
//! `bake [FOLDER]` takes the recordings from another folder.

use std::{error::Error, fs, path::Path, time::Instant};

use apm_md::traj::Trajectory;
use apm_scene::{
    Frame, Library,
    frame::AtomsId,
    layer::Grown,
    recording::Footage,
    shot::{Orbit, Viewport},
    story::Director,
};

/// Where `bake-md` puts its recordings.
const RECORDINGS: &str = "web/assets/md";

fn read(folder: &str, name: &str, extension: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let path = format!("{folder}/{name}.{extension}");
    Ok(fs::read(&path).map_err(|error| format!("{path}: {error}. Run `just md` first."))?)
}

/// The growth of a whole layer, step by step.
fn layer(folder: &str) -> Result<Grown, Box<dyn Error>> {
    Grown::read(&read(folder, "ridges", "json")?, &read(folder, "ridges", "apmt")?)
}

/// A recording by name, with the frames at which things happen.
fn footage(folder: &str, name: &str) -> Result<Footage, Box<dyn Error>> {
    let read = |extension: &str| read(folder, name, extension);
    let about: serde_json::Value = serde_json::from_slice(&read("json")?)?;
    let events = about["events"].as_array().ok_or("no events")?;
    let event =
        |event: &serde_json::Value| Some((event["name"].as_str()?.into(), event["frame"].as_u64()? as usize));
    let cut = |cut: &serde_json::Value| Some((cut["frame"].as_u64()? as usize, cut["time_ps"].as_f64()? as f32));
    let cuts = about["cuts"].as_array().into_iter().flatten().filter_map(cut).collect();
    Ok(Footage {
        name: name.into(),
        cuts,
        run: Trajectory::from_bytes(&read("apmt")?)?,
        events: events.iter().filter_map(event).collect(),
    })
}

/// Fails unless the tour shows its recordings while the narrator speaks of them. Drawn atoms would do in their place, and
/// nobody would notice.
fn check_tour(library: &Library) -> Result<(), Box<dyn Error>> {
    let director = Director::new(library.kits.clone());
    let cues = director.timeline().cues();
    let view = Viewport::new((1280, 720), 1.0, [0.0, 0.0], 1.0);
    let mut frame = Frame::default();
    let mut is_shown = |line: &str, atoms: &[AtomsId]| {
        (0..=40).any(|tick| {
            let t = cues.start(line) + (cues.end(line) - cues.start(line)) * tick as f32 / 40.0;
            director.compose(t, &view, &Orbit::default(), &mut frame);
            frame.atom_updates.iter().any(|(updated, _)| atoms.contains(updated))
        })
    };
    let laying = library.kits.laying.as_ref().ok_or("no recording of a pair being laid")?;
    for (line, atoms) in [("place", &laying.atoms[..]), ("etch", &[library.kits.crumb.atoms])] {
        if !is_shown(line, atoms) {
            return Err(format!("the tour never shows its recording during the line {line}").into());
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let clock = Instant::now();
    let folder = std::env::args().nth(1).unwrap_or_else(|| RECORDINGS.into());
    let library = Library::build(Some(footage(&folder, "lay")?), &layer(&folder)?, footage(&folder, "etch")?);
    let bytes = library.to_bytes();
    let path = Path::new(apm_tools::LIBRARY);
    fs::create_dir_all(path.parent().expect("has a folder"))?;
    fs::write(path, &bytes)?;
    let triangles: usize = library.assets.meshes.iter().map(|asset| asset.mesh.indices.len() / 3).sum();
    let atoms: usize = library.assets.atoms.iter().map(Vec::len).sum();
    println!(
        "{} meshes, {triangles} triangles, {atoms} atoms, {:.1} MB in {:.1?}",
        library.assets.meshes.len(),
        bytes.len() as f64 / 1e6,
        clock.elapsed(),
    );
    check_tour(&library)
}
