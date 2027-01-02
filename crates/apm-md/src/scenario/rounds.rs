//! Three landings in the periodic groove of close_row.xyz.
//! The file gives minimised shapes, not elapsed times. Germanium uses
//! carbon in Trajectory and is identified by its permanent number.

use glam::DVec3;

use crate::{
    element::Element,
    metadata::Event,
    structure::{Atom, Role, Structure},
    traj::{Observables, Trajectory},
};

/// Site order on the repeating five-site slab.
pub const SITES: [i32; 3] = [0, 2, 1];
/// Number of recorded landings.
pub const ROUNDS: usize = SITES.len();
const ACROSS: f64 = 3.567;
const ALONG: f64 = ACROSS * std::f64::consts::FRAC_1_SQRT_2;

fn centre(round: usize) -> DVec3 {
    DVec3::new((SITES[round] as f64 - 0.75) * ALONG, 0.375 * ACROSS, 0.)
}

fn nearest(mut p: DVec3) -> DVec3 {
    for (i, span) in [5. * ALONG, 2. * ACROSS].into_iter().enumerate() {
        p[i] -= span * (p[i] / span).round();
    }
    p
}
/// The numbers of the atoms: first the tool, then what it carries in each round, and after the takers, the diamond.
const TOOL: usize = 37;
const CARRIED: usize = 4;
const DIAMOND: usize = 117;
/// Two atoms of carbon, and carbon and germanium, count as bonded up to here, Å.
const BONDED: f64 = 1.75;
const HELD: f64 = 2.3;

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

/// One stroke, indexed by permanent atom number rather than file order.
pub struct Landing {
    /// Slab, pair, then tool, in Å relative to the site.
    pub run: Trajectory,
    /// Permanent number of each trajectory slot.
    pub numbers: Vec<usize>,
    /// Nominal drive heights in Å, independent of the tilt of the handle.
    pub heights: Vec<f32>,
    /// Contact, release and separation.
    pub events: Vec<Event>,
}

/// How the tool lays its pair in each round, with when that has `landed`, when it is `released`, and when the tool is `gone`.
pub fn read(text: &str) -> Result<[Landing; ROUNDS], String> {
    let pictures = pictures(text)?;
    let rounds = [0, 1, 2].map(|round| landing(&pictures, round));
    let [first, second, third] = rounds;
    Ok([first?, second?, third?])
}

fn landing(pictures: &[Picture], round: usize) -> Result<Landing, String> {
    let middle = centre(round);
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
    // Choose each slab atom's image once. Re-wrapping a moving atom at
    // every sample can send it across the entire cell in a single step.
    let relative = |n: usize, at: DVec3| {
        let (id, _, start) = first[n];
        if role(id) == Role::Workpiece { nearest(start - middle) + (at - start) } else { at - middle }
    };
    let element = |name: &str| if name == "H" { Element::H } else { Element::C };
    let atoms = kept.iter().map(|&n| {
        let (id, name, at) = first[n];
        (id, name, relative(n, at))
    });
    let atoms = atoms.map(|(number, name, at)| Atom::at_rest(element(name), role(number), at)).collect();
    let mut run = Trajectory::new(&Structure { atoms }, 1.0);
    for (title, atoms) in &frames {
        if atoms.iter().zip(first).any(|(a, b)| a.0 != b.0) || atoms.len() != first.len() {
            return Err(format!("other atoms in {title}"));
        }
        run.push(&kept.iter().map(|n| relative(*n, atoms[*n].2)).collect::<Vec<_>>(), Observables::default());
    }
    // Whether an atom of the pair is near one of the others, by their numbers.
    let near = |atoms: &[Numbered], others: std::ops::Range<usize>, reach: f64| {
        let held = atoms.iter().filter(|atom| pair.contains(&atom.0));
        held.clone().any(|a| {
            atoms.iter().any(|b| others.contains(&b.0) && b.1 != "H" && nearest(a.2 - b.2).length() < reach)
        })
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
    let numbers = kept.iter().map(|&n| first[n].0).collect();
    let mut heights = vec![];
    for (name, _) in &frames[..=gone] {
        heights.push(
            name.split_whitespace()
                .next()
                .unwrap()
                .rsplit('-')
                .next()
                .unwrap()
                .parse::<f32>()
                .map_err(|_| format!("no drive height in {name}"))?,
        );
    }
    heights.resize(frames.len(), heights[gone]);
    Ok(Landing { run, numbers, heights, events })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURES: &str = include_str!("../../data/close_row.xyz");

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
        assert_eq!(names.len(), 275);
        assert_eq!(pictures.len(), 229);
        let mut last = std::collections::BTreeMap::new();
        for (_, atoms) in &pictures {
            for &(id, element, pos) in atoms {
                last.insert(id, (element, pos));
            }
        }
        let slab = &pictures[227].1;
        for (element, count) in [("C", 96), ("H", 30)] {
            assert_eq!(slab.iter().filter(|a| a.1 == element).count(), count);
        }
        for (hydrogen, tip) in (217..227).zip((247..307).step_by(6)) {
            assert!(nearest(last[&hydrogen].1 - last[&tip].1).length() < 1.3);
        }
        for r in 0..3 {
            for (h, tip) in [(39 + 4 * r, 57 + 12 * r), (40 + 4 * r, 63 + 12 * r)] {
                assert!(last[&h].1.distance(last[&tip].1) < 1.3);
            }
            let start = &pictures[0].1;
            let end = &pictures[[124, 173, 228][r]].1;
            let contacts = |frame: &[Numbered]| {
                let mut bonds = vec![];
                for &(i, a, x) in frame {
                    for &(j, b, y) in frame {
                        let d = if a == "H" || b == "H" {
                            1.3
                        } else if a == "Ge" || b == "Ge" {
                            HELD
                        } else {
                            BONDED
                        };
                        if i < j && x.distance(y) < d {
                            bonds.push((i, j));
                        }
                    }
                }
                bonds
            };
            assert_eq!(contacts(start), contacts(end));
        }
    }

    /// Both isolated pairs have feet. The last pair has two lateral contacts too.
    #[test]
    fn three_pairs_are_laid() {
        let source = pictures(PICTURES).unwrap();
        for (r, Landing { run, events, numbers, .. }) in read(PICTURES).unwrap().into_iter().enumerate() {
            assert_eq!(
                events.iter().map(|event| event.name.as_str()).collect::<Vec<_>>(),
                ["landed", "released", "gone"]
            );
            assert!(events[0].frame <= events[1].frame, "{events:?}");
            let last = run.frame_count() - 1;
            let payload: Vec<usize> = (0..run.atom_count()).filter(|n| run.roles[*n] == Role::Payload).collect();
            let at = |i: usize| DVec3::from_array(run.frame(last)[i].map(f64::from));
            for &(id, _, position) in &source[[123, 172, 227][r]].1 {
                let slot = numbers.iter().position(|&n| n == id).unwrap();
                assert!(nearest(at(slot) + centre(r) - position).length() < 1e-5, "round {r}, atom {id}");
            }
            for atom in payload {
                let others = (0..run.atom_count()).filter(|&i| {
                    i != atom
                        && numbers[i] >= TOOL
                        && run.elements[i] == Element::C
                        && nearest(at(atom) - at(i)).length() < BONDED
                });
                assert_eq!(others.count(), if r == 2 { 3 } else { 2 });
            }
        }
    }
}
