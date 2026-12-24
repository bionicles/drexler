//! The `.apmt` trajectory format.
//!
//! Little-endian throughout. `N` atoms, `F` frames.
//!
//! | bytes | type | content |
//! |---|---|---|
//! | 4 | | magic `APMT` |
//! | 4 | `u32` | version, 1 |
//! | 4 | `u32` | `N` |
//! | 4 | `u32` | `F` |
//! | 4 | `f32` | time between frames, fs |
//! | 24 | `f32 × 6` | quantisation box: min x, y, z, max x, y, z, Å |
//! | `N` | `u8` | [`Element`] code: 0 C, 1 H |
//! | `N` | `u8` | [`Role`] code: 0 workpiece, 1 anchor, 2 tool, 3 payload |
//! | `N` | `u8` | [`Motion`] code: 0 free, 1 fixed, 2 driven |
//! | `6 N F` | | positions, see below |
//! | `16 F` | `f32 × 4` | per frame: potential energy eV, temperature K, handle work eV, tool height Å |
//!
//! A coordinate is quantised to `u16` as `65535 (x − min) / (max − min)`. Each frame stores its
//! `3 N` coordinates (x, y, z of atom 0, then of atom 1, …) as the wrapping difference from the
//! previous frame (from zero for the first), zigzag-folded so that small motions give small
//! numbers, and split into a plane of `3 N` low bytes followed by a plane of `3 N` high bytes.
//! The file is meant to be served gzipped; the folding and the planes are what make it compress.
//!
//! The box is deliberately larger than the atoms' extent, so that the quantisation step is
//! [`QUANTUM`] and thermal noise is not stored more finely than it matters.

use std::ops::Range;

use glam::DVec3;

use crate::bond_table::BondTable;
use crate::covalent::{BondRange, SurrogateBond};
use crate::element::Element;
use crate::neighbor::{Boundary, NeighborLists};
use crate::structure::{Atom, Motion, Role, Structure};

const MAGIC: [u8; 4] = *b"APMT";
const VERSION: u32 = 1;

/// Position resolution of written files, Å.
pub const QUANTUM: f32 = 0.005;

/// Scalar observables recorded with each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Observables {
    /// Potential energy relative to the first frame, eV.
    pub potential_energy: f32,
    /// Kinetic temperature of the free atoms, K.
    pub temperature: f32,
    /// Work done on the system by the handle since the first frame, eV.
    pub handle_work: f32,
    /// Height of the lowest tool atom (not payload) above the resting plane of the surface
    /// carbons, Å; for two blocks, the mean gap between their facing hydrogen planes; for
    /// etching, unused.
    pub tool_height: f32,
}

impl Observables {
    fn to_array(self) -> [f32; 4] {
        [self.potential_energy, self.temperature, self.handle_work, self.tool_height]
    }

    fn from_array([potential_energy, temperature, handle_work, tool_height]: [f32; 4]) -> Self {
        Self { potential_energy, temperature, handle_work, tool_height }
    }
}

/// A recorded simulation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trajectory {
    /// Time between frames, fs.
    pub frame_dt_fs: f32,
    /// Element of each atom.
    pub elements: Vec<Element>,
    /// Role of each atom.
    pub roles: Vec<Role>,
    /// How each atom was moved.
    pub motions: Vec<Motion>,
    /// Observables of each frame.
    pub observables: Vec<Observables>,
    /// Positions of all atoms in frame 0, then frame 1, and so on.
    positions: Vec<[f32; 3]>,
}

/// Why a byte string is not a readable trajectory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The file does not start with `APMT`.
    BadMagic,
    /// The file was written by an unknown version of the format.
    UnsupportedVersion(u32),
    /// The file ends early, or has trailing bytes.
    WrongLength,
    /// An element, role or motion code is not defined.
    UnknownCode(u8),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadMagic => write!(f, "not an APMT trajectory"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported APMT version {v}"),
            Self::WrongLength => write!(f, "trajectory length does not match its header"),
            Self::UnknownCode(code) => write!(f, "unknown per-atom code {code}"),
        }
    }
}

impl std::error::Error for ReadError {}

impl Trajectory {
    /// An empty trajectory of the atoms in `structure`.
    pub fn new(structure: &Structure, frame_dt_fs: f32) -> Self {
        Self {
            frame_dt_fs,
            elements: structure.elements(),
            roles: structure.atoms.iter().map(|a| a.role).collect(),
            motions: structure.atoms.iter().map(|a| a.motion).collect(),
            observables: Vec::new(),
            positions: Vec::new(),
        }
    }

    /// Appends a frame.
    pub fn push(&mut self, positions: &[DVec3], observables: Observables) {
        assert_eq!(positions.len(), self.atom_count());
        self.positions.extend(positions.iter().map(|x| x.as_vec3().to_array()));
        self.observables.push(observables);
    }

    /// Number of atoms.
    pub fn atom_count(&self) -> usize {
        self.elements.len()
    }

    /// Number of frames.
    pub fn frame_count(&self) -> usize {
        self.observables.len()
    }

    /// Positions in one frame, Å.
    pub fn frame(&self, index: usize) -> &[[f32; 3]] {
        let n = self.atom_count();
        &self.positions[index * n..(index + 1) * n]
    }

    /// Splits `t01 ∈ [0, 1]`, the fraction of the whole recording, into a frame and the fraction
    /// of the way to the next one.
    fn locate(&self, t01: f32) -> (usize, usize, f32) {
        let last = self.frame_count().saturating_sub(1);
        let t = t01.clamp(0.0, 1.0) * last as f32;
        let frame = (t as usize).min(last);
        (frame, (frame + 1).min(last), t - frame as f32)
    }

    /// Positions at `t01 ∈ [0, 1]`, interpolated linearly between frames.
    pub fn sample(&self, t01: f32, out: &mut Vec<[f32; 3]>) {
        out.clear();
        if self.frame_count() == 0 {
            return;
        }
        let (a, b, s) = self.locate(t01);
        let mix = |(p, q): (&[f32; 3], &[f32; 3])| std::array::from_fn(|axis| p[axis] + s * (q[axis] - p[axis]));
        out.extend(self.frame(a).iter().zip(self.frame(b)).map(mix));
    }

    /// Observables at `t01 ∈ [0, 1]`, interpolated linearly between frames.
    pub fn sample_observables(&self, t01: f32) -> Observables {
        if self.frame_count() == 0 {
            return Observables::default();
        }
        let (a, b, s) = self.locate(t01);
        let (p, q) = (self.observables[a].to_array(), self.observables[b].to_array());
        Observables::from_array(std::array::from_fn(|i| p[i] + s * (q[i] - p[i])))
    }

    /// The frames in `stretches` one after the other, as a recording of its own.
    pub fn excerpt(&self, stretches: &[Range<usize>]) -> Self {
        let n = self.atom_count();
        Self {
            frame_dt_fs: self.frame_dt_fs,
            elements: self.elements.clone(),
            roles: self.roles.clone(),
            motions: self.motions.clone(),
            observables: stretches.iter().flat_map(|s| &self.observables[s.clone()]).copied().collect(),
            positions: stretches.iter().flat_map(|s| &self.positions[s.start * n..s.end * n]).copied().collect(),
        }
    }

    /// Pairs of bonded atoms in one frame, as defined by [`bonds`]. A recording does not know of
    /// surrogate bonds: these are found only as long as a C–C bond of their length would be.
    pub fn bonds(&self, frame: usize) -> Vec<(u32, u32)> {
        let positions: Vec<DVec3> = self.frame(frame).iter().map(|x| to_dvec3(*x)).collect();
        bonds(&self.elements, &positions)
    }

    /// The atoms of one frame, at rest.
    pub fn structure(&self, frame: usize) -> Structure {
        let atoms = self
            .frame(frame)
            .iter()
            .enumerate()
            .map(|(i, x)| Atom {
                motion: self.motions[i],
                ..Atom::at_rest(self.elements[i], self.roles[i], to_dvec3(*x))
            })
            .collect();
        Structure { atoms }
    }

    /// Serialises the trajectory.
    pub fn to_bytes(&self) -> Vec<u8> {
        let floor = |axis: usize| self.positions.iter().map(|x| x[axis]).fold(f32::INFINITY, f32::min);
        let min: [f32; 3] = std::array::from_fn(floor);
        let max = min.map(|m| m + QUANTUM * f32::from(u16::MAX));

        let mut out = Vec::new();
        out.extend(MAGIC);
        for word in [VERSION, self.atom_count() as u32, self.frame_count() as u32] {
            out.extend(word.to_le_bytes());
        }
        let floats = [self.frame_dt_fs].into_iter().chain(min).chain(max);
        floats.for_each(|x| out.extend(x.to_le_bytes()));
        out.extend(self.elements.iter().map(|&e| e as u8));
        out.extend(self.roles.iter().map(|&r| r as u8));
        out.extend(self.motions.iter().map(|&m| m as u8));

        let quantum = quantum(min, max);
        let mut last = vec![0u16; 3 * self.atom_count()];
        for frame in 0..self.frame_count() {
            let folded: Vec<u16> = self
                .frame(frame)
                .iter()
                .flat_map(|x| std::array::from_fn::<_, 3, _>(|k| ((x[k] - min[k]) / quantum[k]).round() as u16))
                .zip(&mut last)
                .map(|(now, last)| zigzag(now.wrapping_sub(std::mem::replace(last, now))))
                .collect();
            out.extend(folded.iter().map(|v| v.to_le_bytes()[0]));
            out.extend(folded.iter().map(|v| v.to_le_bytes()[1]));
        }
        for observables in &self.observables {
            observables.to_array().iter().for_each(|x| out.extend(x.to_le_bytes()));
        }
        out
    }

    /// Reads a serialised trajectory.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ReadError> {
        let mut input = Input(bytes);
        if input.take(4)? != MAGIC {
            return Err(ReadError::BadMagic);
        }
        let version = input.u32()?;
        if version != VERSION {
            return Err(ReadError::UnsupportedVersion(version));
        }
        let (atoms, frames) = (input.u32()? as usize, input.u32()? as usize);
        let frame_dt_fs = input.f32()?;
        let min = [input.f32()?, input.f32()?, input.f32()?];
        let max = [input.f32()?, input.f32()?, input.f32()?];
        let elements = input.codes(atoms, Element::from_index)?;
        let roles = input.codes(atoms, Role::from_code)?;
        let motions = input.codes(atoms, Motion::from_code)?;

        let quantum = quantum(min, max);
        // Bounds-check before allocating, so a corrupt header cannot request absurd memory.
        let expected = atoms.checked_mul(6).and_then(|n| n.checked_add(16)?.checked_mul(frames));
        if expected != Some(input.0.len()) {
            return Err(ReadError::WrongLength);
        }
        let mut positions = Vec::with_capacity(atoms * frames);
        let mut last = vec![0u16; 3 * atoms];
        for _ in 0..frames {
            let (low, high) = (input.take(3 * atoms)?, input.take(3 * atoms)?);
            for ((last, &l), &h) in last.iter_mut().zip(low).zip(high) {
                *last = last.wrapping_add(unzigzag(u16::from_le_bytes([l, h])));
            }
            positions.extend(
                last.as_chunks::<3>()
                    .0
                    .iter()
                    .map(|q| std::array::from_fn::<_, 3, _>(|k| min[k] + f32::from(q[k]) * quantum[k])),
            );
        }
        let observables = (0..frames)
            .map(|_| {
                let row = [input.f32()?, input.f32()?, input.f32()?, input.f32()?];
                Ok(Observables::from_array(row))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { frame_dt_fs, elements, roles, motions, observables, positions })
    }
}

/// Pairs of atoms that the potential regards as at least half bonded, see
/// [`BondTable::formed`]. Takes about a millisecond for a thousand atoms.
pub fn bonds(elements: &[Element], positions: &[DVec3]) -> Vec<(u32, u32)> {
    bonds_with(elements, positions, &[], Boundary::Open)
}

/// The same in a system with surrogate bonds, which hold on for longer than C–C bonds, or in one
/// that repeats.
pub fn bonds_with(
    elements: &[Element],
    positions: &[DVec3],
    surrogates: &[SurrogateBond],
    boundary: Boundary,
) -> Vec<(u32, u32)> {
    let mut table = BondTable::new(elements.to_vec(), BondRange::Screened);
    table.set_surrogates(surrogates.to_vec());
    let mut lists = NeighborLists::new(0.0);
    lists.set_bond_range(table.longest());
    lists.refresh(positions, boundary, None, |_, _| false);
    table.update(positions, boundary, &lists);
    table.formed()
}

fn to_dvec3(x: [f32; 3]) -> DVec3 {
    glam::Vec3::from_array(x).as_dvec3()
}

fn quantum(min: [f32; 3], max: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|k| (max[k] - min[k]) / f32::from(u16::MAX))
}

/// Maps 0, −1, 1, −2, … to 0, 1, 2, 3, …
fn zigzag(x: u16) -> u16 {
    (x << 1) ^ ((x as i16) >> 15) as u16
}

fn unzigzag(x: u16) -> u16 {
    (x >> 1) ^ (x & 1).wrapping_neg()
}

/// Cursor over the input bytes.
struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], ReadError> {
        let (head, tail) = self.0.split_at_checked(count).ok_or(ReadError::WrongLength)?;
        self.0 = tail;
        Ok(head)
    }

    fn word(&mut self) -> Result<[u8; 4], ReadError> {
        let (head, tail) = self.0.split_first_chunk().ok_or(ReadError::WrongLength)?;
        self.0 = tail;
        Ok(*head)
    }

    fn u32(&mut self) -> Result<u32, ReadError> {
        self.word().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Result<f32, ReadError> {
        self.word().map(f32::from_le_bytes)
    }

    fn codes<T>(&mut self, count: usize, decode: fn(u8) -> Option<T>) -> Result<Vec<T>, ReadError> {
        self.take(count)?.iter().map(|&code| decode(code).ok_or(ReadError::UnknownCode(code))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Trajectory {
        let atom = |element, role, x| Atom::at_rest(element, role, DVec3::splat(x));
        let structure = Structure {
            atoms: vec![atom(Element::C, Role::Workpiece, 0.0), atom(Element::H, Role::Payload, 0.6)],
        };
        let mut trajectory = Trajectory::new(&structure, 50.0);
        for k in 0..4 {
            let positions: Vec<DVec3> = structure.positions().iter().map(|x| *x * (1.0 - f64::from(k))).collect();
            trajectory.push(&positions, Observables { temperature: k as f32, ..Default::default() });
        }
        trajectory
    }

    #[test]
    fn zigzag_round_trips() {
        for x in [0, 1, 2, 32_767, 32_768, 65_534, 65_535] {
            assert_eq!(unzigzag(zigzag(x)), x);
        }
        assert_eq!(zigzag(1u16.wrapping_neg()), 1);
    }

    #[test]
    fn bytes_round_trip_within_the_quantum() {
        let original = example();
        let read = Trajectory::from_bytes(&original.to_bytes()).unwrap();
        assert_eq!(read.elements, original.elements);
        assert_eq!(read.roles, original.roles);
        assert_eq!(read.observables, original.observables);
        for frame in 0..original.frame_count() {
            for (a, b) in read.frame(frame).iter().zip(original.frame(frame)) {
                assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 0.51 * QUANTUM));
            }
        }
    }

    #[test]
    fn sampling_interpolates_and_clamps() {
        let trajectory = example();
        let mut out = Vec::new();
        trajectory.sample(0.5, &mut out);
        assert!((out[1][0] + 0.3).abs() < 1e-6);
        trajectory.sample(7.0, &mut out);
        assert_eq!(out, trajectory.frame(3));
        assert!((trajectory.sample_observables(0.5).temperature - 1.5).abs() < 1e-6);
    }

    #[test]
    fn an_excerpt_keeps_the_chosen_frames() {
        let whole = example();
        let excerpt = whole.excerpt(&[0..1, 2..4]);
        assert_eq!(excerpt.frame_count(), 3);
        assert_eq!(excerpt.frame(1), whole.frame(2));
        assert_eq!(excerpt.observables[2], whole.observables[3]);
    }

    #[test]
    fn bonds_follow_distance() {
        let trajectory = example();
        assert_eq!(trajectory.bonds(0), vec![(0, 1)]);
        assert!(trajectory.bonds(3).is_empty());
    }

    #[test]
    fn malformed_input_is_rejected() {
        let bytes = example().to_bytes();
        assert_eq!(Trajectory::from_bytes(b"nope"), Err(ReadError::BadMagic));
        let truncated = &bytes[..bytes.len() - 1];
        assert_eq!(Trajectory::from_bytes(truncated), Err(ReadError::WrongLength));
        let mut absurd = bytes.clone();
        absurd[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Trajectory::from_bytes(&absurd), Err(ReadError::WrongLength));
        let mut future = bytes;
        future[4] = 9;
        assert_eq!(Trajectory::from_bytes(&future), Err(ReadError::UnsupportedVersion(9)));
    }
}
