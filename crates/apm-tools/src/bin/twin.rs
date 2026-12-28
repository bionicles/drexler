//! Asks the twin of the line: `twin [wanted=1] [days=365] [seed=1]`. Prints what every station could do, how the line runs day and
//! night while things break, whether the twin finds out what, and which changes lead to more cars a day.

use apm_core::{
    Factory,
    twin::{Fault, Line, Planner, Suspects, Trouble, route, run, stock::Dock, works::Works},
};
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
    let suspects = Suspects::new(&line, wanted);
    for (seed, fault) in (7..).zip(Fault::ALL) {
        let seen = line.with(fault, 0.5, wanted).noisy(seed);
        println!("  {:<8}{:?}", format!("{fault:?}"), suspects.diagnose(&seen));
    }

    println!("\nPace of the works if so many pieces fail, with 1, 2, 3 gates");
    for scrap in [0.0135, 0.02, 0.05] {
        for waiting in 0..=2 {
            let share = [1, 2, 3].map(|gates| Works { scrap, gates, waiting }.share(60, seed));
            println!("  {:.1} %, {waiting} sets waiting: {share:.2?}", 100.0 * scrap);
        }
    }

    println!("\nMills for a car every thirty seconds, for the car as it is and for a light one");
    for (name, line) in [("as it is", line), ("light", line.lighter())] {
        println!("  {name:<10}{:.2?}", line.stack(86_400.0 / line.arms));
    }

    let (dock, factory) = (Dock::demo(), Factory::demo());
    let shift = dock.run(&line, 1.0);
    println!("\nA day at the dock of the last scene, for one of its two machines");
    println!(
        "  {:.0} cars, and blocks run out after {:.1?} hours",
        shift.carbon.new,
        shift.waited.map(|days| days * 24.0)
    );
    println!("  {:.2?}\n  carbon that is missing: {:.1e} cars", shift.carbon, shift.carbon.missing(dock.stock));

    println!(
        "\nHow long a chamber may stand still before the car is late, s, if 0 or 1 sets of parts wait everywhere"
    );
    for stage in [1, 4, 8, 13] {
        let patience = [0, 1].map(|waiting| route::patience(&factory, stage, waiting));
        println!("  stage {:<4}{patience:.2?}", stage + 1);
    }

    let planner = Planner::new(&line);
    for (has_old_cars, how) in [(false, "all blocks new"), (true, "with old cars")] {
        for goal in [1.0, 24.0, 240.0, 2880.0] {
            println!("\nThe way to {goal} cars a day, {how}");
            for step in planner.way(goal, has_old_cars) {
                println!("  {:<10}{:<66}{:>8.1}", format!("{:?}", step.station), step.change.what, step.cars);
            }
        }
    }
}
