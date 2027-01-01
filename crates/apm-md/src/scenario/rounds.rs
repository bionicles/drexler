//! Two rounds of one tool on the same piece of diamond, as `scripts/two_rounds.py` has calculated them, as recordings like the
//! others: how it comes down and lays its pair, and how it leaves. In the second round, the last two bonds close when it has gone.
//!
//! There was no heat, and nothing was timed. Every picture is a shape at rest, with the tool at another height. Recordings know only carbon
//! and hydrogen, so the two germanium atoms of the tool count as carbon there. [`crate::build::ridge_tool`] knows better: it has
//! the tool's atoms in the same order.

use glam::DVec3;

use crate::{
    element::Element,
    metadata::Event,
    structure::{Atom, Role, Structure},
    traj::{Observables, Trajectory},
};

/// How many rounds there are.
pub const ROUNDS: usize = 2;
/// The middle of the place where the first pair belongs, at the height of the surface, in the script's axes, Å: *x* along the rows,
/// *y* across them. The next place is so much further along.
const TARGET: DVec3 = DVec3::new(0.630_56, 1.337_63, 0.0);
const NEXT: f64 = 5.044_5;
/// The numbers of the atoms: first the tool, then what it carries in each round, and after the takers, the diamond.
const TOOL: usize = 37;
const CARRIED: usize = 4;
const DIAMOND: usize = 69;
/// Two atoms of carbon, and carbon and germanium, count as bonded up to here, Å.
const BONDED: f64 = 1.75;
const HELD: f64 = 2.45;

/// An atom: its number, its element, and where it is.
type Numbered<'a> = (usize, &'a str, DVec3);

/// A picture: its title, and its atoms.
type Picture<'a> = (&'a str, Vec<Numbered<'a>>);

/// All pictures, in the order of time.
fn pictures(text: &str) -> Result<Vec<Picture<'_>>, String> {
    let mut lines = text.lines();
    let mut found = vec![];
    while let Some(count) = lines.next().filter(|line| !line.trim().is_empty()) {
        let count: usize = count.trim().parse().map_err(|_| format!("no number of atoms: {count}"))?;
        let title = lines.next().ok_or("no title")?;
        let atom = |line: &'_ str| -> Option<(usize, DVec3)> {
            let mut words = line.split_whitespace().skip(1);
            let mut number = || words.next()?.parse::<f64>().ok();
            let at = DVec3::new(number()?, number()?, number()?);
            Some((number()? as usize, at))
        };
        let atoms = lines.by_ref().take(count).map(|line| {
            let (number, at) = atom(line).ok_or_else(|| format!("not an atom: {line}"))?;
            Ok((number, line.split_whitespace().next().unwrap_or_default(), at))
        });
        found.push((title, atoms.collect::<Result<_, String>>()?));
    }
    Ok(found)
}

/// How the tool lays its pair in each round, with when that has `landed`, when it is `released`, and when the tool is `gone`.
pub fn read(text: &str) -> Result<[(Trajectory, Vec<Event>); ROUNDS], String> {
    let pictures = pictures(text)?;
    let rounds = [0, 1].map(|round| landing(&pictures, round));
    let [first, second] = rounds;
    Ok([first?, second?])
}

fn landing(pictures: &[Picture], round: usize) -> Result<(Trajectory, Vec<Event>), String> {
    let middle = TARGET + DVec3::X * NEXT * round as f64;
    let word = format!("{}-landing", round + 1);
    let mut frames: Vec<_> = pictures.iter().filter(|(title, _)| title.starts_with(&word)).cloned().collect();
    let gone = frames.len().checked_sub(1).ok_or_else(|| format!("nothing lands in round {}", round + 1))?;
    // What happens after that is without the tool, which stays where it is.
    let (after, away) = (format!("{}-closing", round + 1), frames[gone].1.clone());
    for (title, atoms) in pictures.iter().filter(|(title, _)| title.starts_with(&after)) {
        let now = away.iter().map(|old| *atoms.iter().find(|atom| atom.0 == old.0).unwrap_or(old));
        frames.push((title, now.collect()));
    }
    let first = &frames[0].1;
    let pair = [0, 1].map(|n| TOOL + CARRIED * round + n);
    let role = |number: usize| match number {
        _ if number < TOOL => Role::Tool,
        _ if pair.contains(&number) => Role::Payload,
        _ => Role::Workpiece,
    };
    // First the block, then the pair, and then the tool, like the drawn one.
    let order = |number: usize| match role(number) {
        Role::Workpiece => (0, number),
        Role::Payload => (1, number),
        _ => (2, number),
    };
    let mut kept: Vec<usize> = (0..first.len()).collect();
    kept.sort_by_key(|n| order(first[*n].0));
    let element = |name: &str| if name == "H" { Element::H } else { Element::C };
    let atoms = kept.iter().map(|n| first[*n]);
    let atoms = atoms.map(|(number, name, at)| Atom::at_rest(element(name), role(number), at - middle)).collect();
    let mut run = Trajectory::new(&Structure { atoms }, 1.0);
    for (title, atoms) in &frames {
        if atoms.iter().zip(first).any(|(a, b)| a.0 != b.0) || atoms.len() != first.len() {
            return Err(format!("other atoms in {title}"));
        }
        run.push(&kept.iter().map(|n| atoms[*n].2 - middle).collect::<Vec<_>>(), Observables::default());
    }
    // Whether an atom of the pair is near one of the others, by their numbers.
    let near = |atoms: &[Numbered], others: std::ops::Range<usize>, reach: f64| {
        let held = atoms.iter().filter(|atom| pair.contains(&atom.0));
        held.clone()
            .any(|a| atoms.iter().any(|b| others.contains(&b.0) && b.1 != "H" && a.2.distance(b.2) < reach))
    };
    let event = |name: &str, holds: &dyn Fn(&[Numbered]) -> bool| {
        // From which picture on it stays true.
        let last = frames.iter().rposition(|(_, atoms)| !holds(atoms)).map_or(0, |frame| frame + 1);
        let found = (last < frames.len()).then_some(last);
        found.map(|frame| Event { name: name.into(), frame }).ok_or(format!("the pair is never {name}"))
    };
    let events = vec![
        event("landed", &|atoms| near(atoms, DIAMOND..usize::MAX, BONDED))?,
        event("released", &|atoms| !near(atoms, 0..2, HELD))?,
        Event { name: "gone".into(), frame: gone },
    ];
    Ok((run, events))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURES: &str = include_str!("../../data/two_rounds.xyz");

    /// No atom comes from nowhere, and none is lost: whatever is not in a picture waits elsewhere.
    #[test]
    fn every_atom_is_there_once() {
        let pictures = pictures(PICTURES).unwrap();
        let mut names = std::collections::BTreeMap::new();
        for (title, atoms) in &pictures {
            let mut numbers: Vec<usize> = atoms.iter().map(|atom| atom.0).collect();
            numbers.sort_unstable();
            assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]), "{title}: an atom is there twice");
            for (number, name, _) in atoms {
                assert_eq!(names.entry(*number).or_insert(*name), name, "{title}: atom {number} has changed");
            }
        }
        // The tool, two molecules, four takers and the piece of diamond.
        assert_eq!(names.len(), 165);
        assert!(names.keys().copied().eq(0..165));
    }

    /// Each round leaves its pair with four bonds of the right length, and nothing on the tool.
    #[test]
    fn both_pairs_are_laid() {
        for (run, events) in read(PICTURES).unwrap() {
            assert_eq!(
                events.iter().map(|event| event.name.as_str()).collect::<Vec<_>>(),
                ["landed", "released", "gone"]
            );
            assert!(events[0].frame < events[1].frame, "{events:?}");
            let last = run.frame_count() - 1;
            let payload: Vec<usize> = (0..run.atom_count()).filter(|n| run.roles[*n] == Role::Payload).collect();
            let bonds = run.bonds(last);
            for atom in payload {
                let others = bonds.iter().filter(|(a, b)| *a as usize == atom || *b as usize == atom);
                assert_eq!(others.count(), 3, "the diamond below, the row beside, and the other one of the pair");
            }
        }
    }
}
