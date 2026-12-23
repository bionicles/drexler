//! Builds the geometry library and writes it for the web app and the other tools.

use std::{error::Error, fs, path::Path, time::Instant};

use apm_md::traj::Trajectory;
use apm_scene::{Library, library::Footage};

/// Where `bake-md` puts its recordings.
const RECORDINGS: &str = "web/assets/md";

/// A recording by name, with the frames at which things happen.
fn footage(name: &str) -> Result<Footage, Box<dyn Error>> {
    let read = |extension: &str| {
        let path = format!("{RECORDINGS}/{name}.{extension}");
        fs::read(&path).map_err(|error| format!("{path}: {error}. Run `just md` first."))
    };
    let about: serde_json::Value = serde_json::from_slice(&read("json")?)?;
    let events = about["events"].as_array().ok_or("no events")?;
    let event =
        |event: &serde_json::Value| Some((event["name"].as_str()?.into(), event["frame"].as_u64()? as usize));
    Ok(Footage {
        name: name.into(),
        run: Trajectory::from_bytes(&read("apmt")?)?,
        events: events.iter().filter_map(event).collect(),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let clock = Instant::now();
    let footage = ["abstract", "place", "snap"].map(footage).into_iter().collect::<Result<_, _>>()?;
    let library = Library::build(footage);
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
