//! Lists when the chambers on the way in have something to do: `scan [from=1] [to=2] [steps=240] [product=0]
//! [method=line]`, in cycles of the outermost chamber. Without `product`, only says for each how often that is.

use apm_core::Method;
use apm_scene::factory::Factory;
use apm_tools::{Args, load_library};

const STAGES: u32 = 14;

fn main() {
    let args = Args::read();
    let (from, to) = (f64::from(args.number("from", 1.0)), f64::from(args.number("to", 2.0)));
    let steps = args.number("steps", 240.0) as u32;
    let factory = Factory::new(if args.get("method") == Some("line") { Method::Line } else { Method::Arms });
    let library = load_library();
    for (number, product) in library.kits.products.iter().enumerate() {
        let listed = args.get("product").map(|text| text.parse() == Ok(number));
        if listed == Some(false) {
            continue;
        }
        let mut busy = 0;
        for step in 0..=steps {
            let cycles = from + (to - from) * f64::from(step) / f64::from(steps);
            let stages: String = (0..STAGES)
                .map(|depth| if factory.hero_is_busy(product, i64::MAX, cycles, depth) { '#' } else { '.' })
                .collect();
            busy += u32::from(!stages.contains('.'));
            if listed.is_some() {
                println!("{cycles:.4} {stages}");
            }
        }
        println!(
            "{}: all stages busy {:.0} % of the time",
            product.name,
            100.0 * f64::from(busy) / f64::from(steps + 1)
        );
    }
}
