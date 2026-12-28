//! Asks the twin of the line: `twin [wanted=1] [days=365] [seed=1]`. Prints what every station could do, how the line runs day and
//! night while things break, whether the twin finds out what, and which changes lead to more cars a day.

use apm_core::twin::{CHANGES, Fault, Line, Trouble, diagnose, plan, run, without_old_cars};
use apm_tools::Args;

fn main() {
    let args = Args::read();
    let wanted = f64::from(args.number("wanted", 1.0));
    let line = Line::demo();

    println!("What every station could do, cars a day");
    for (station, cars) in line.limits() {
        println!("  {:<10}{cars:>10.2}", format!("{station:?}"));
    }
    println!("\nForecast for {wanted} a day, if nothing breaks\n  {:.2?}", line.forecast(wanted));

    let [days, seed] = [("days", 365.0), ("seed", 1.0)].map(|(name, usual)| args.number(name, usual) as u64);
    let record = run(&line, wanted, &Trouble::default(), days as usize, seed);
    println!(
        "\n{days} days in which things break: {:.2} a day, {:.2} on a bad day",
        record.average, record.bad_day
    );
    println!("  shelves never below {:.2} cars", record.least);
    println!("  what held it back, share of the time (gas, mills, cooling, arms): {:.2?}", record.held_back);

    println!("\nWhat is wrong? Faults of size 0.5, seen through gauges that are a little off");
    for (seed, fault) in (7..).zip(Fault::ALL) {
        let seen = line.with(fault, 0.5, wanted).noisy(seed);
        println!("  {:<8}{:?}", format!("{fault:?}"), diagnose(&line, wanted, &seen));
    }

    for (changes, how) in [(without_old_cars(), "all blocks new"), (CHANGES.to_vec(), "with old cars")] {
        for goal in [24.0, 240.0, 2880.0] {
            println!("\nThe way to {goal} cars a day, {how}");
            for step in plan(&line, goal, &changes) {
                println!("  {:<10}{:<66}{:>8.1}", format!("{:?}", step.station), step.change.what, step.cars);
            }
        }
    }
}
