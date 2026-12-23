//! A set of atoms with the bookkeeping the scenarios and the trajectory format need.

use glam::{DQuat, DVec3};
use serde::{Deserialize, Serialize};

use crate::element::Element;

/// What an atom is for. The discriminant is the on-disk code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Role {
    /// Part of the object being built.
    Workpiece = 0,
    /// Part of the workpiece that is held still.
    Anchor = 1,
    /// Part of the tool.
    Tool = 2,
    /// Transferred between tool and workpiece.
    Payload = 3,
}

impl Role {
    /// Inverse of `role as u8`.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Workpiece),
            1 => Some(Self::Anchor),
            2 => Some(Self::Tool),
            3 => Some(Self::Payload),
            _ => None,
        }
    }
}

/// How an atom's motion is determined. The discriminant is the on-disk code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Motion {
    /// Newton's (or Langevin's) equation.
    #[default]
    Free = 0,
    /// Never moves.
    Fixed = 1,
    /// Follows the prescribed path of the tool handle.
    Driven = 2,
}

impl Motion {
    /// Inverse of `motion as u8`.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Free),
            1 => Some(Self::Fixed),
            2 => Some(Self::Driven),
            _ => None,
        }
    }
}

/// One atom of a [`Structure`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atom {
    /// Chemical element.
    pub element: Element,
    /// Purpose.
    pub role: Role,
    /// How it moves.
    pub motion: Motion,
    /// Position, Å.
    pub position: DVec3,
    /// Velocity, Å/fs.
    pub velocity: DVec3,
}

impl Atom {
    /// A free atom at rest.
    pub fn at_rest(element: Element, role: Role, position: DVec3) -> Self {
        Self { element, role, motion: Motion::Free, position, velocity: DVec3::ZERO }
    }
}

/// An ordered collection of atoms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Structure {
    /// The atoms; their order is their identity everywhere else in the crate.
    pub atoms: Vec<Atom>,
}

impl Structure {
    /// Elements in atom order.
    pub fn elements(&self) -> Vec<Element> {
        self.atoms.iter().map(|a| a.element).collect()
    }

    /// Positions in atom order.
    pub fn positions(&self) -> Vec<DVec3> {
        self.atoms.iter().map(|a| a.position).collect()
    }

    /// Whether each atom is free to move.
    pub fn movable(&self) -> Vec<bool> {
        self.atoms.iter().map(|a| a.motion == Motion::Free).collect()
    }

    /// Overwrites the positions in atom order.
    pub fn set_positions(&mut self, positions: &[DVec3]) {
        assert_eq!(positions.len(), self.atoms.len());
        for (atom, &x) in self.atoms.iter_mut().zip(positions) {
            atom.position = x;
        }
    }

    /// Moves every atom.
    pub fn translate(&mut self, by: DVec3) {
        for atom in &mut self.atoms {
            atom.position += by;
        }
    }

    /// Rotates every atom about the origin.
    pub fn rotate(&mut self, by: DQuat) {
        for atom in &mut self.atoms {
            atom.position = by * atom.position;
            atom.velocity = by * atom.velocity;
        }
    }

    /// Appends the atoms of `other` and returns the index of the first of them.
    pub fn append(&mut self, other: &Self) -> usize {
        let offset = self.atoms.len();
        self.atoms.extend_from_slice(&other.atoms);
        offset
    }

    /// Index of the atom of `element` nearest to `point`.
    pub fn nearest(&self, element: Element, point: DVec3) -> usize {
        self.atoms
            .iter()
            .enumerate()
            .filter(|(_, a)| a.element == element)
            .min_by(|(_, a), (_, b)| {
                let distance = |atom: &Atom| atom.position.distance_squared(point);
                distance(a).total_cmp(&distance(b))
            })
            .map(|(i, _)| i)
            .expect("structure contains the element")
    }
}
