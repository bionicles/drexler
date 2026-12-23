//! Draws one product from several angles: `turntable [product] [style] [dark] [cut]`. With `cut` its
//! 27 parts are pulled apart, then put back without the front or top ones, to judge the interior.

use std::{path::Path, time::Instant};

use apm_geom::{Detail, Mesh, Product, blocks::volumes};
use apm_render::{Quality, STYLES};
use apm_scene::{Assets, Camera, Frame, Instance, MeshId};
use apm_tools::{Picture, Studio};
use glam::{Affine3A, Quat, UVec3, Vec3};

/// One picture: yaw and pitch in degrees, how far parts move away from the middle relative to their
/// distance from it, and the first layer of parts to leave out along each axis.
struct View(f32, f32, f32, UVec3);

const EVERY_PART: UVec3 = UVec3::splat(3);
const WHOLE: [View; 4] = [
    View(35.0, 14.0, 0.0, EVERY_PART),
    View(-140.0, 22.0, 0.0, EVERY_PART),
    View(90.0, 4.0, 0.0, EVERY_PART),
    View(20.0, 55.0, 0.0, EVERY_PART),
];
const CUT: [View; 4] = [
    View(35.0, 14.0, 0.45, EVERY_PART),
    View(-140.0, 22.0, 0.45, EVERY_PART),
    View(18.0, 14.0, 0.0, UVec3::new(3, 3, 2)),
    View(20.0, 50.0, 0.0, UVec3::new(3, 2, 3)),
];

/// A mesh, which part it is, and where that part's middle is relative to the product's.
struct Piece {
    mesh: MeshId,
    part: UVec3,
    center: Vec3,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let wanted = args.first().map_or("car", String::as_str);
    let style = STYLES.iter().position(|s| has(s.id)).unwrap_or(0);
    let product = Product::catalogue().into_iter().map(|make| make()).find(|p| p.id == wanted).expect("product");

    let clock = Instant::now();
    let mut assets = Assets::default();
    let (views, pieces, suffix) = match has("cut") {
        true => (CUT, parts(&product, &mut assets), "-cut"),
        false => (WHOLE, vec![whole(&product, &mut assets)], ""),
    };
    let triangles: usize = assets.meshes.iter().map(|asset| asset.mesh.indices.len() / 3).sum();
    println!("{} meshes, {triangles} triangles in {:?}", pieces.len(), clock.elapsed());
    print_masses(&product);

    let mut studio = Studio::new(&assets, (900, 560), Quality { scale: 2.0, ..Default::default() });
    println!("{}", studio.adapter);
    studio.renderer.set_style(style);
    studio.renderer.darkness = f32::from(has("dark"));
    let pictures: Vec<Picture> = views
        .iter()
        .map(|&View(yaw, pitch, spread, hidden)| {
            let turn = Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(-pitch.to_radians());
            let distance = 1.7 * product.bounds.size().length() * (1.0 + spread);
            let eye = turn * Vec3::Z * distance;
            let mut frame =
                Frame { camera: Camera::looking(turn * Vec3::NEG_Z, 0.5, distance), ..Default::default() };
            for (number, piece) in (0..).zip(&pieces).filter(|(_, piece)| piece.part.cmplt(hidden).all()) {
                let at = piece.center * (1.0 + spread) - eye;
                frame.draw(piece.mesh, Instance::new(Affine3A::from_translation(at)).tag(number));
            }
            studio.draw(&frame)
        })
        .collect();
    let path = format!("out/turntable-{wanted}-{}{suffix}.png", STYLES[style].id);
    Picture::sheet(&pictures, 2).save(Path::new(&path)).expect("write");
    println!("wrote {path}");
}

fn whole(product: &Product, assets: &mut Assets) -> Piece {
    let mut mesh = Mesh::of(&product.solids, Detail::light(product.length() / 260.0));
    mesh.translate(-product.bounds.center());
    Piece { mesh: assets.plain(mesh), part: UVec3::ZERO, center: Vec3::ZERO }
}

fn parts(product: &Product, assets: &mut Assets) -> Vec<Piece> {
    let detail = Detail::light(product.length() / 190.0);
    let blocks = product.grid.blocks(&product.solids, detail, 0.0);
    blocks
        .map(|block| Piece {
            mesh: assets.plain(block.mesh),
            part: block.at,
            center: block.cell.center() - product.bounds.center(),
        })
        .collect()
}

fn print_masses(product: &Product) {
    let mut total = 0.0;
    for (material, volume) in volumes(&product.solids, product.length() / 200.0) {
        let mass = volume * material.get().lattice(material.get().fill).density();
        total += mass;
        println!("{material:?}: {volume:.3e} m³ → {mass:.3} kg");
    }
    println!("total: {total:.3} kg");
}
