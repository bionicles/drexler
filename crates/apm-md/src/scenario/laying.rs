//! A pair that a tool lays next to another one, in quantum mechanics: what `scripts/lay_pair.py` has filmed, as a recording
//! like the others.
//!
//! Recordings know only carbon and hydrogen, so the two germanium atoms of the tool count as carbon there.
//! [`crate::build::ridge_tool`] knows better: it has the tool's atoms in the same order.

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::{
    element::Element,
    metadata::Event,
    structure::{Atom, Role, Structure},
    traj::{Observables, Trajectory},
};

/// The middle of the place where the pair belongs, at the height of the surface, in the script's axes, Å: *x* along the rows,
/// *y* across them.
const TARGET: DVec3 = DVec3::new(0.630_56, 1.337_63, 0.0);
/// Where atoms count as bonded, Å: two carbons, and carbon with germanium.
const BONDED: f64 = 1.85;
const HELD: f64 = 2.45;

/// How it was calculated.
pub const METHOD: &str = "GFN2-xTB with tblite, Langevin dynamics at 300 K; heavy hydrogens, 4 u";

/// What came of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct About {
    /// How it was calculated.
    pub method: String,
    /// Time between two frames, fs.
    pub frame_dt_fs: f64,
    /// `bonded`: from here on, both atoms of the pair are bonded to the surface. `released`: from here on, none is to the tool.
    pub events: Vec<Event>,
}

/// Reads a film in the `xyz` format. The numbers `supports` say which atoms of the surface the pair is to be bonded to.
pub fn read(film: &str, supports: [usize; 2], frame_dt_fs: f64) -> Result<(Trajectory, Vec<Event>), String> {
    let lines: Vec<&str> = film.lines().collect();
    let count: usize = lines.first().and_then(|line| line.trim().parse().ok()).ok_or("no number of atoms")?;
    let mut frames = Vec::new();
    let mut names = Vec::new();
    for frame in lines.chunks_exact(count + 2) {
        let atom = |line: &&str| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |n: usize| words.get(n)?.parse::<f64>().ok();
            Some((words[0].to_string(), DVec3::new(number(1)?, number(2)?, number(3)?) - TARGET))
        };
        let atoms: Vec<_> = frame[2..].iter().map(atom).collect::<Option<_>>().ok_or("not an atom")?;
        let places: Vec<DVec3>;
        (names, places) = atoms.into_iter().unzip();
        frames.push(places);
    }
    let germanium = names.iter().position(|name| name == "Ge").ok_or("no germanium")?;
    let pair = [germanium - 2, germanium - 1];
    let role = |n: usize| match n {
        n if n < pair[0] => Role::Workpiece,
        n if n < germanium => Role::Payload,
        _ => Role::Tool,
    };
    let element = |name: &str| if name == "H" { Element::H } else { Element::C };
    let first = frames.first().ok_or("no frames")?;
    let atoms = names.iter().zip(first).enumerate();
    let atoms = atoms.map(|(n, (name, at))| Atom::at_rest(element(name), role(n), *at)).collect();
    let mut run = Trajectory::new(&Structure { atoms }, frame_dt_fs as f32);
    frames.iter().for_each(|frame| run.push(frame, Observables::default()));

    let near = |frame: &[DVec3], a: usize, b: usize, reach: f64| frame[a].distance(frame[b]) < reach;
    let is_bonded = |frame: &[DVec3]| {
        let on = |[a, b]: [usize; 2]| near(frame, a, supports[0], BONDED) && near(frame, b, supports[1], BONDED);
        on(pair) || on([pair[1], pair[0]])
    };
    let is_free = |frame: &[DVec3]| {
        pair.iter().all(|&atom| (germanium..germanium + 2).all(|tool| !near(frame, atom, tool, HELD)))
    };
    // From which frame on something stays true.
    let from = |holds: &dyn Fn(&[DVec3]) -> bool| {
        let last = frames.iter().rposition(|frame| !holds(frame)).map_or(0, |frame| frame + 1);
        (last < frames.len()).then_some(last)
    };
    let event = |name: &str, frame: Option<usize>| {
        frame.map(|frame| Event { name: name.into(), frame }).ok_or(format!("the pair is never {name}"))
    };
    let events = vec![event("bonded", from(&is_bonded))?, event("released", from(&is_free))?];
    Ok((run, events))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two frames: the pair on the tool, and on the surface.
    #[test]
    fn a_film_tells_when_the_pair_has_changed_hands() {
        let frame = |pair: f64, tool: f64| {
            format!("6\nframe\nC 0 0 0\nC 1.2 0 0\nC 0 0 {pair}\nC 1.2 0 {pair}\nGe 0 0 {tool}\nGe 1.2 0 {tool}\n")
        };
        let film = [frame(4.0, 6.0), frame(1.5, 3.5), frame(1.5, 6.0)].concat();
        let (run, events) = read(&film, [1, 0], 10.0).unwrap();
        assert_eq!((run.frame_count(), run.atom_count()), (3, 6));
        assert_eq!(run.roles[2], Role::Payload);
        assert_eq!(events.iter().map(|event| event.frame).collect::<Vec<_>>(), [1, 2]);
        let failed = read(&[frame(4.0, 6.0), frame(4.0, 9.0)].concat(), [0, 1], 10.0);
        assert!(failed.unwrap_err().contains("bonded"));
    }
}
