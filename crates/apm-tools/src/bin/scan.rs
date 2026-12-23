//! Lists when the hero path is idle: `scan from to`, in cycles of the outermost chamber.

use apm_scene::factory::Factory;
use apm_tools::load_library;

fn main() {
    let bounds: Vec<f64> = std::env::args().skip(1).map(|arg| arg.parse().expect("a number")).collect();
    let (factory, library) = (Factory::default(), load_library());
    for step in 0..=240 {
        let cycles = bounds[0] + (bounds[1] - bounds[0]) * f64::from(step) / 240.0;
        let row: String = (0..14)
            .map(|depth| if factory.hero_is_busy(&library.kits.products[0], cycles, depth) { '#' } else { '.' })
            .collect();
        let phase = factory.hero_cycles(cycles, 1);
        println!("{cycles:.4} {row} stage 2 at {phase:.3}, stage 3 at {:.3}", factory.hero_cycles(cycles, 2));
    }
}
