//! Structural relaxation with the FIRE algorithm
//! (Bitzek et al., *Phys. Rev. Lett.* **97**, 170201 (2006)).

use glam::DVec3;

use crate::potential::{Energy, Potential};

/// Result of a relaxation.
#[derive(Clone, Copy, Debug)]
pub struct Relaxed {
    /// Energy of the final positions.
    pub energy: Energy,
    /// Largest remaining force on a movable atom, eV/Å.
    pub max_force: f64,
}

/// Moves the atoms marked `movable` downhill until no force exceeds `tolerance` (eV/Å) or
/// `max_steps` have been taken.
pub fn relax(
    potential: &mut Potential,
    positions: &mut [DVec3],
    movable: &[bool],
    tolerance: f64,
    max_steps: usize,
) -> Relaxed {
    // Displacements per unit force and time; every atom is given the same mass.
    const DT_START: f64 = 0.05;
    const DT_MAX: f64 = 0.25;
    const MIX_START: f64 = 0.1;
    const MAX_MOVE: f64 = 0.1;

    let mut velocities = vec![DVec3::ZERO; positions.len()];
    let (mut dt, mut mix, mut downhill_steps) = (DT_START, MIX_START, 0);
    let mut energy = potential.eval(positions);
    let mut steps = 0;
    loop {
        let force = |i: usize| {
            if movable[i] { potential.forces()[i] } else { DVec3::ZERO }
        };
        let max_force = (0..positions.len()).map(|i| force(i).length()).fold(0.0, f64::max);
        if max_force < tolerance || steps == max_steps {
            return Relaxed { energy, max_force };
        }
        let (mut power, mut v2, mut f2) = (0.0, 0.0, 0.0);
        for (i, v) in velocities.iter().enumerate() {
            power += v.dot(force(i));
            v2 += v.length_squared();
            f2 += force(i).length_squared();
        }
        if power > 0.0 {
            let along = mix * (v2 / f2).sqrt();
            for (i, v) in velocities.iter_mut().enumerate() {
                *v = *v * (1.0 - mix) + force(i) * along;
            }
            downhill_steps += 1;
            if downhill_steps > 5 {
                dt = (dt * 1.1).min(DT_MAX);
                mix *= 0.99;
            }
        } else {
            velocities.fill(DVec3::ZERO);
            dt *= 0.5;
            mix = MIX_START;
            downhill_steps = 0;
        }
        for (i, (x, v)) in positions.iter_mut().zip(&mut velocities).enumerate() {
            *v += force(i) * dt;
            *x += (*v * dt).clamp_length_max(MAX_MOVE);
        }
        energy = potential.eval(positions);
        steps += 1;
    }
}
