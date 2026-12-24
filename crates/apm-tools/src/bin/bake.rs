//! Builds the geometry library and writes it for the web app and the other tools.
//!
//! `bake [FOLDER]` takes the recordings from another folder.

use std::{error::Error, fs, path::Path, time::Instant};

use apm_md::traj::Trajectory;
use apm_scene::{Library, layer::Grown, recording::Footage};

/// Where `bake-md` puts its recordings.
const RECORDINGS: &str = "web/assets/md";

fn read(folder: &str, name: &str, extension: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let path = format!("{folder}/{name}.{extension}");
    Ok(fs::read(&path).map_err(|error| format!("{path}: {error}. Run `just md` first."))?)
}

/// The growth of a whole layer, step by step.
fn layer(folder: &str) -> Result<Grown, Box<dyn Error>> {
    Grown::read(&read(folder, "layer", "json")?, &read(folder, "layer", "apmt")?)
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

fn main() -> Result<(), Box<dyn Error>> {
    let clock = Instant::now();
    let folder = std::env::args().nth(1).unwrap_or_else(|| RECORDINGS.into());
    let tools = ["abstract", "place"].map(|name| footage(&folder, name)).into_iter().collect::<Result<_, _>>()?;
    let library = Library::build(tools, &layer(&folder)?, footage(&folder, "etch")?);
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
    Ok(())
}
