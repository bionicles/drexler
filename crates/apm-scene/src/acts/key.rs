//! What the colours in the picture mean.

use serde::Serialize;

use crate::timeline::Cues;

/// The name of a paint, and what it stands for.
pub type Meaning = (&'static str, &'static str);

/// Kinds of blocks.
pub const BLOCKS: &[Meaning] = &[
    ("Skin", "skin"),
    ("Frame", "frame"),
    ("Battery", "battery"),
    ("Motor", "motor"),
    ("Computer", "computer"),
    ("Conductor", "wire"),
];
/// What there is in a mill.
pub const MILL: &[Meaning] = &[
    ("Computer", "the block"),
    ("Coral", "carbon on its way to it"),
    ("Tool", "tools"),
    ("Germanium", "germanium"),
    ("Mustard", "earlier pairs in the groove"),
    ("Carbon", "carbon"),
    ("Hydrogen", "hydrogen"),
];
/// Atoms where there are only two kinds.
pub const ATOMS: &[Meaning] = &[("Carbon", "carbon"), ("Hydrogen", "hydrogen")];

/// Some colours, and when they need to be explained.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Key {
    /// From when to when, s.
    pub span: [f32; 2],
    /// What they mean.
    pub meanings: &'static [Meaning],
}

/// Everything that a film of the tour has to explain, in order of time.
pub fn keys(cues: &Cues) -> Vec<Key> {
    let between = |from: &str, to: &str, meanings| Key { span: [from, to].map(|line| cues.start(line)), meanings };
    vec![between("arrive", "exit", BLOCKS), between("kinds", "source", BLOCKS), between("guard", "rate", MILL)]
}

/// The blocks that are to be explained at `t`, if there are any.
pub fn of_blocks(keys: &[Key], t: f32) -> Option<&'static [Meaning]> {
    let is_on = |key: &&Key| (key.span[0]..key.span[1]).contains(&t) && std::ptr::eq(key.meanings, BLOCKS);
    keys.iter().find(is_on).map(|key| key.meanings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::Timeline;

    #[test]
    fn keys_come_one_after_the_other_and_name_paints_that_exist() {
        let keys = keys(&Timeline::load().cues());
        assert!(keys.windows(2).all(|pair| pair[0].span[1] <= pair[1].span[0]));
        let names: Vec<String> = apm_geom::Paint::ALL.iter().map(|paint| format!("{paint:?}")).collect();
        for (paint, _) in keys.iter().flat_map(|key| key.meanings).chain(ATOMS) {
            assert!(names.contains(&paint.to_string()), "{paint}");
        }
        assert!(of_blocks(&keys, keys[0].span[0]).is_some() && of_blocks(&keys, keys[2].span[0]).is_none());
    }
}
