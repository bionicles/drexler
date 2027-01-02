//! The library as one compact file.
//!
//! `u32` length, that much JSON (handles, counts, stream lengths), then raw streams. Meshes are stored so
//! that they gzip well: vertices in order of first use, positions on a grid of [`GRID`] steps, everything
//! as the difference from what came before, and each kind of number in a stream of its own.

use std::sync::Arc;

use apm_geom::{Atom, Mesh, mesh::Vertex};
use apm_md::traj::Trajectory;
use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::{
    frame::{Assets, MeshAsset, Structure},
    library::{Kits, Library},
};

/// Steps along a mesh's longest side. A chamber filling a phone screen has fewer pixels.
const GRID: f32 = 8191.0;

#[derive(Serialize, Deserialize)]
struct Header {
    kits: Kits,
    meshes: Vec<MeshHeader>,
    /// Bytes in each of the mesh streams.
    streams: [u32; STREAMS],
    /// Atoms in each group.
    atoms: Vec<u32>,
    /// Bytes in each recording.
    recordings: Vec<u32>,
}

#[derive(Serialize, Deserialize)]
struct MeshHeader {
    half: Vec3,
    structure: Structure,
    vertices: u32,
    indices: u32,
    /// Lowest corner and longest side of the grid.
    low: Vec3,
    side: f32,
}

/// Position low and high bytes, normals, paints, index low, middle and high bytes.
const STREAMS: usize = 7;

impl Library {
    /// Serialises the library.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut streams = [const { Vec::new() }; STREAMS];
        let meshes = self.assets.meshes.iter().map(|asset| pack(asset, &mut streams)).collect();
        let recordings: Vec<Vec<u8>> = self.kits.clone().runs().map(|run| run.to_bytes()).collect();
        let header = Header {
            kits: self.kits.clone(),
            meshes,
            streams: std::array::from_fn(|stream| streams[stream].len() as u32),
            atoms: self.assets.atoms.iter().map(|group| group.len() as u32).collect(),
            recordings: recordings.iter().map(|bytes| bytes.len() as u32).collect(),
        };
        let json = serde_json::to_vec(&header).expect("header serialises");
        let mut bytes = (json.len() as u32).to_le_bytes().to_vec();
        bytes.extend(json);
        streams.iter().for_each(|stream| bytes.extend(stream));
        self.assets.atoms.iter().for_each(|group| bytes.extend_from_slice(bytemuck::cast_slice(group)));
        recordings.iter().for_each(|recording| bytes.extend(recording));
        bytes
    }

    /// Reads what [`Library::to_bytes`] wrote.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut rest = bytes;
        let length = u32::from_le_bytes(take(&mut rest, 4)?.try_into().expect("four bytes"));
        let mut header: Header =
            serde_json::from_slice(take(&mut rest, length as usize)?).map_err(|error| error.to_string())?;
        let mut streams: [&[u8]; STREAMS] = [&[]; STREAMS];
        for (stream, length) in streams.iter_mut().zip(header.streams) {
            *stream = take(&mut rest, length as usize)?;
        }
        let mut assets = Assets::default();
        for mesh in &header.meshes {
            assets.mesh(unpack(mesh, &mut streams)?);
        }
        for count in header.atoms {
            let bytes = take(&mut rest, count as usize * size_of::<Atom>())?;
            // The file gives no alignment guarantee, so copy atom by atom.
            let atoms = bytes.as_chunks::<{ size_of::<Atom>() }>().0.iter();
            assets.atoms(atoms.map(|atom| bytemuck::pod_read_unaligned(atom)).collect());
        }
        for (run, length) in header.kits.runs().zip(header.recordings) {
            let bytes = take(&mut rest, length as usize)?;
            *run = Arc::new(Trajectory::from_bytes(bytes).map_err(|error| error.to_string())?);
        }
        header.kits.corner.prepare();
        header.kits.measure(&assets);
        Ok(Self { assets, kits: header.kits })
    }
}

fn pack(asset: &MeshAsset, streams: &mut [Vec<u8>; STREAMS]) -> MeshHeader {
    let Mesh { vertices, indices } = &asset.mesh;
    // Number vertices by first use. An index is then "new", or some way back from the newest.
    let mut numbers = vec![u32::MAX; vertices.len()];
    let mut order: Vec<&Vertex> = Vec::new();
    let [low_bytes, high_bytes, normals, paints, index_bytes @ ..] = streams;
    for &index in indices {
        let newest = order.len() as u32;
        let number = &mut numbers[index as usize];
        if *number == u32::MAX {
            *number = newest;
            order.push(&vertices[index as usize]);
        }
        let back = (newest - *number).to_le_bytes();
        index_bytes.iter_mut().zip(back).for_each(|(stream, byte)| stream.push(byte));
    }

    let positions = || order.iter().map(|vertex| Vec3::from(vertex.position));
    let low = positions().reduce(Vec3::min).unwrap_or_default();
    let side = (positions().reduce(Vec3::max).unwrap_or_default() - low).max_element().max(f32::MIN_POSITIVE);
    for axis in 0..3 {
        let mut last = 0;
        for position in positions() {
            let step = ((position[axis] - low[axis]) / side * GRID).round() as i16;
            let [a, b] = fold(step - last).to_le_bytes();
            low_bytes.push(a);
            high_bytes.push(b);
            last = step;
        }
        let mut last = 0;
        for vertex in &order {
            normals.push(vertex.normal[axis].wrapping_sub(last) as u8);
            last = vertex.normal[axis];
        }
    }
    paints.extend(order.iter().map(|vertex| vertex.paint[0]));
    MeshHeader {
        half: asset.half,
        structure: asset.structure,
        vertices: order.len() as u32,
        indices: indices.len() as u32,
        low,
        side,
    }
}

fn unpack(header: &MeshHeader, streams: &mut [&[u8]; STREAMS]) -> Result<MeshAsset, String> {
    let count = header.vertices as usize;
    let [low_bytes, high_bytes, normals, paints, index_bytes @ ..] = streams;
    let paints = take(paints, count)?;
    let mut vertices: Vec<Vertex> = paints
        .iter()
        .map(|&paint| Vertex { position: [0.0; 3], normal: [0; 4], paint: [paint, 0, 0, 0] })
        .collect();
    for axis in 0..3 {
        let steps = take(low_bytes, count)?.iter().zip(take(high_bytes, count)?);
        let mut last = 0;
        for (vertex, (&a, &b)) in vertices.iter_mut().zip(steps) {
            last += unfold(u16::from_le_bytes([a, b]));
            vertex.position[axis] = header.low[axis] + f32::from(last) / GRID * header.side;
        }
        let mut last = 0i8;
        for (vertex, &step) in vertices.iter_mut().zip(take(normals, count)?) {
            last = last.wrapping_add(step as i8);
            vertex.normal[axis] = last;
        }
    }
    let count = header.indices as usize;
    let mut planes = [&[][..]; 3];
    for (plane, stream) in planes.iter_mut().zip(index_bytes) {
        *plane = take(stream, count)?;
    }
    let mut newest = 0;
    let indices = (0..count)
        .map(|at| {
            let back = u32::from_le_bytes([planes[0][at], planes[1][at], planes[2][at], 0]);
            let index = newest - back;
            newest += u32::from(back == 0);
            index
        })
        .collect();
    Ok(MeshAsset { mesh: Mesh { vertices, indices }, half: header.half, structure: header.structure })
}

/// Maps small numbers of either sign to small numbers.
fn fold(step: i16) -> u16 {
    ((step << 1) ^ (step >> 15)) as u16
}

fn unfold(folded: u16) -> i16 {
    (folded >> 1) as i16 ^ -((folded & 1) as i16)
}

fn take<'a>(rest: &mut &'a [u8], count: usize) -> Result<&'a [u8], String> {
    let (head, tail) = rest.split_at_checked(count).ok_or("library file is truncated")?;
    *rest = tail;
    Ok(head)
}

#[cfg(test)]
mod tests {
    use apm_geom::{Detail, machines};

    use super::*;

    #[test]
    fn folding_is_reversible() {
        for step in [0, 1, -1, 8191, -8191, i16::MAX, i16::MIN] {
            assert_eq!(unfold(fold(step)), step);
        }
    }

    #[test]
    fn meshes_round_trip_to_within_the_grid() {
        let mesh = Mesh::of(&machines::hand(), Detail::light(0.01));
        let asset = MeshAsset { mesh, half: Vec3::ONE, structure: Structure::Blocks { bevelled: true } };
        let mut streams = [const { Vec::new() }; STREAMS];
        let headers = [pack(&asset, &mut streams), pack(&asset, &mut streams)];
        let mut cursors = streams.each_ref().map(Vec::as_slice);
        for header in &headers {
            let again = unpack(header, &mut cursors).unwrap();
            assert_eq!(again.structure, asset.structure);
            assert_eq!(again.mesh.indices.len(), asset.mesh.indices.len());
            for (a, b) in again.mesh.indices.iter().zip(&asset.mesh.indices) {
                let (a, b) = (again.mesh.vertices[*a as usize], asset.mesh.vertices[*b as usize]);
                assert!(Vec3::from(a.position).distance(b.position.into()) < header.side / GRID);
                assert_eq!((a.normal, a.paint), (b.normal, b.paint));
            }
        }
        assert!(cursors.iter().all(|rest| rest.is_empty()));
    }
}
