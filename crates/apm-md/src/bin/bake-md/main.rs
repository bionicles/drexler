//! Bakes the mechanosynthesis scenarios into `web/assets/md/`.
//!
//! ```text
//! cargo run --release --bin bake-md -- [--only NAME]... [--out DIR] [--threads N]
//!     [--seeds N] [--slow-seeds N] [--snap-seeds N] [--peel-seeds N] [--etch-seeds N]
//! ```
//!
//! The names are `abstract`, `place`, `snap`, `peel` and `etch`; without `--only` all are baked.
//! `peel` starts from the end of the `snap.apmt` found in the output folder.
//!
//! Every experiment is repeated with seeds `1..=N` (the larger ones run with fewer). The first
//! successful run is written out, and the success statistics over all runs go into its metadata.

mod report;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

use apm_md::metadata::Metadata;
use apm_md::scenario::etch::EtchExperiment;
use apm_md::scenario::peel::{self, PeelExperiment, SPEEDS, Way};
use apm_md::scenario::snap::SnapExperiment;
use apm_md::scenario::tool_run::{SLOWER, ToolExperiment, ToolRun};
use apm_md::scenario::{abstraction, placement};
use apm_md::traj::Trajectory;

/// Everything there is to bake, in this order.
const NAMES: [&str; 5] = ["abstract", "place", "snap", "peel", "etch"];

struct Options {
    /// What to bake; everything if empty.
    only: Vec<String>,
    out: PathBuf,
    seeds: u64,
    slow_seeds: u64,
    snap_seeds: u64,
    peel_seeds: u64,
    etch_seeds: u64,
    threads: usize,
}

impl Options {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut options = Self {
            only: Vec::new(),
            out: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/assets/md"),
            seeds: 24,
            slow_seeds: 4,
            snap_seeds: 8,
            peel_seeds: 4,
            etch_seeds: 4,
            threads: thread::available_parallelism()?.get(),
        };
        let mut args = std::env::args().skip(1);
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--only" if NAMES.contains(&value.as_str()) => options.only.push(value),
                "--only" => return Err(format!("unknown experiment {value}; there are {NAMES:?}").into()),
                "--out" => options.out = value.into(),
                "--seeds" => options.seeds = value.parse()?,
                "--slow-seeds" => options.slow_seeds = value.parse()?,
                "--snap-seeds" => options.snap_seeds = value.parse()?,
                "--peel-seeds" => options.peel_seeds = value.parse()?,
                "--etch-seeds" => options.etch_seeds = value.parse()?,
                "--threads" => options.threads = value.parse()?,
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(options)
    }

    fn wants(&self, name: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|only| only == name)
    }

    /// Runs `experiment` with seeds `1..=seeds` on all threads; results are in order of seed.
    fn repeat<T: Send>(&self, seeds: u64, experiment: impl Fn(u64) -> T + Sync) -> Vec<T> {
        let seeds: Vec<u64> = (1..=seeds).collect();
        self.spread(&seeds, |&seed| experiment(seed))
    }

    /// Does `job` with every item on all threads; results are in the order of the items.
    fn spread<I: Sync, T: Send>(&self, items: &[I], job: impl Fn(&I) -> T + Sync) -> Vec<T> {
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::new());
        thread::scope(|scope| {
            for _ in 0..self.threads.min(items.len()) {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(index) else {
                            break;
                        };
                        let result = job(item);
                        results.lock().expect("no run panicked").push((index, result));
                    }
                });
            }
        });
        let mut results = results.into_inner().expect("no run panicked");
        results.sort_by_key(|(index, _)| *index);
        results.into_iter().map(|(_, result)| result).collect()
    }

    fn save(&self, name: &str, trajectory: &Trajectory, metadata: &Metadata) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(&self.out)?;
        fs::write(self.out.join(format!("{name}.apmt")), trajectory.to_bytes())?;
        let json = serde_json::to_string_pretty(metadata)?;
        fs::write(self.out.join(format!("{name}.json")), json + "\n")?;
        println!("{name}: {}", report::summary(metadata));
        Ok(())
    }
}

/// Index of the first run without a failure.
fn first_success<'a>(
    name: &str,
    failures: impl Iterator<Item = &'a Option<String>> + Clone,
) -> Result<usize, Box<dyn Error>> {
    let success = failures.clone().position(Option::is_none);
    success.ok_or_else(|| format!("{name}: no seed succeeded: {:?}", failures.collect::<Vec<_>>()).into())
}

/// Runs one tool experiment with every seed and picks the first success.
fn perform(
    options: &Options,
    name: &str,
    experiment: &ToolExperiment,
) -> Result<(Vec<ToolRun>, usize), Box<dyn Error>> {
    let runs = options.repeat(options.seeds, |seed| experiment.run(seed));
    let chosen = first_success(name, runs.iter().map(|run| &run.failure))?;
    Ok((runs, chosen))
}

/// The two reactions. The second goes on where the first successful run of the first ends.
fn bake_tools(options: &Options) -> Result<(), Box<dyn Error>> {
    let abstract_h = abstraction::experiment();
    let slab = if options.wants("abstract") {
        let (mut runs, chosen) = perform(options, "abstract", &abstract_h)?;
        let metadata = report::abstraction(&abstract_h, &runs, chosen);
        options.save("abstract", &runs[chosen].trajectory, &metadata)?;
        runs.swap_remove(chosen)
    } else {
        let mut runs = (1..=options.seeds).map(|seed| abstract_h.run(seed));
        runs.find(|run| run.failure.is_none()).ok_or("abstract: no seed succeeded")?
    };
    if options.wants("place") {
        let place_c = placement::experiment(&abstract_h, &slab);
        let (runs, chosen) = perform(options, "place", &place_c)?;
        let plan: Vec<(f64, u64)> =
            SLOWER.iter().flat_map(|&speed| (1..=options.slow_seeds).map(move |seed| (speed, seed))).collect();
        let slow = options.spread(&plan, |&(speed, seed)| (speed, place_c.run_at(seed, speed)));
        let metadata = report::placement(&place_c, &runs, &slow, chosen);
        options.save("place", &runs[chosen].trajectory, &metadata)?;
    }
    Ok(())
}

fn bake_snap(options: &Options) -> Result<(), Box<dyn Error>> {
    let snap = SnapExperiment::new();
    let runs = options.repeat(options.snap_seeds, |seed| snap.run(seed));
    let chosen = first_success("snap", runs.iter().map(|run| &run.failure))?;
    let metadata = report::snap(&snap, &runs, chosen);
    options.save("snap", &runs[chosen].trajectory, &metadata)
}

/// Both ways of parting the blocks at every speed. The one from the edge at the lowest speed is
/// recorded.
fn bake_peel(options: &Options) -> Result<(), Box<dyn Error>> {
    let path = options.out.join("snap.apmt");
    let bytes = fs::read(&path).map_err(|e| format!("{}: {e}; bake `snap` first", path.display()))?;
    let peel = PeelExperiment::new(peel::contact(&Trajectory::from_bytes(&bytes)?));
    let mut plan = Vec::new();
    for way in [Way::FromEdge, Way::Straight] {
        plan.extend(SPEEDS.iter().flat_map(|&speed| (1..=options.peel_seeds).map(move |seed| (way, speed, seed))));
    }
    let runs = options.spread(&plan, |&(way, speed, seed)| peel.run(way, speed, seed));
    let still =
        options.spread(&[Way::FromEdge, Way::Straight], |&way| (way, peel.quasi_static(way, peel::STATIC_STEP)));
    let recorded = runs.iter().take(options.peel_seeds as usize);
    let chosen = first_success("peel", recorded.map(|run| &run.failure))?;
    let metadata = report::peel(&peel, &runs, &still, chosen);
    options.save("peel", &runs[chosen].trajectory, &metadata)
}

fn bake_etch(options: &Options) -> Result<(), Box<dyn Error>> {
    let etch = EtchExperiment::new();
    let runs = options.repeat(options.etch_seeds, |seed| etch.run(seed));
    let chosen = first_success("etch", runs.iter().map(|run| &run.failure))?;
    let metadata = report::etch(&etch, &runs, chosen);
    options.save("etch", &runs[chosen].trajectory, &metadata)
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse()?;
    let start = Instant::now();
    if options.wants("abstract") || options.wants("place") {
        bake_tools(&options)?;
    }
    for (name, bake) in [("snap", bake_snap as fn(&Options) -> _), ("peel", bake_peel), ("etch", bake_etch)] {
        if options.wants(name) {
            bake(&options)?;
        }
    }
    println!("done in {:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
