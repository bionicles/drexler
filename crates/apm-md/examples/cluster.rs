//! Relaxes a cluster read from standard input, one atom per line as `C x y z held`, with `held` 0
//! or 1, and prints its energy in eV and then the relaxed atoms in the same form.
//! `scripts/layer_steps.py` uses it.

use std::io::Read;

use apm_md::element::Element;
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use glam::DVec3;

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).expect("cannot read standard input");
    let (mut elements, mut positions, mut movable) = (Vec::new(), Vec::new(), Vec::new());
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (symbol, numbers) = line.trim().split_once(' ').expect("no element");
        let numbers: Vec<f64> = numbers.split_whitespace().map(|n| n.parse().expect("not a number")).collect();
        elements.push(if symbol == "C" { Element::C } else { Element::H });
        positions.push(DVec3::from_slice(&numbers));
        movable.push(numbers[3] == 0.0);
    }
    let mut potential = Potential::new(elements.clone(), Boundary::Open, Model::full(8.5));
    let relaxed = relax(&mut potential, &mut positions, &movable, 1e-3, 50_000);
    println!("{:.6}", relaxed.energy.total());
    for ((element, x), free) in elements.iter().zip(&positions).zip(&movable) {
        println!("{} {:.6} {:.6} {:.6} {}", element.symbol(), x.x, x.y, x.z, u8::from(!free));
    }
}
