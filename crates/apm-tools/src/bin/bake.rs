//! Builds the geometry library and writes it for the web app and the other tools.

use std::{error::Error, fs, path::Path, time::Instant};

use apm_scene::Library;

fn main() -> Result<(), Box<dyn Error>> {
    let clock = Instant::now();
    let library = Library::build();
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
