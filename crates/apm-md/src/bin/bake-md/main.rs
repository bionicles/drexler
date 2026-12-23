//! Bakes the mechanosynthesis scenarios into `web/assets/md/`.
//!
//! ```text
//! cargo run --release --bin bake-md -- [--out DIR] [--seeds N] [--snap-seeds N] [--threads N]
//! ```
//!
//! Every experiment is repeated with seeds `1..=N` (the larger nanoblock runs with fewer). The first successful run is written out, and
//! the success statistics over all runs go into its metadata.

mod report;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

use apm_md::metadata::Metadata;
use apm_md::scenario::snap::SnapExperiment;
use apm_md::scenario::tool_run::{ToolExperiment, ToolRun};
use apm_md::scenario::{abstraction, placement};
use apm_md::traj::Trajectory;

struct Options {
    out: PathBuf,
    seeds: u64,
    snap_seeds: u64,
    threads: usize,
}

impl Options {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut options = Self {
            out: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/assets/md"),
            seeds: 24,
            snap_seeds: 8,
            threads: thread::available_parallelism()?.get(),
        };
        let mut args = std::env::args().skip(1);
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--out" => options.out = value.into(),
                "--seeds" => options.seeds = value.parse()?,
                "--snap-seeds" => options.snap_seeds = value.parse()?,
                "--threads" => options.threads = value.parse()?,
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(options)
    }

    /// Runs `experiment` with seeds `1..=seeds` on all threads; results are in order of seed.
    fn repeat<T: Send>(&self, seeds: u64, experiment: impl Fn(u64) -> T + Sync) -> Vec<T> {
        let next = AtomicU64::new(1);
        let results = Mutex::new(Vec::new());
        thread::scope(|scope| {
            for _ in 0..self.threads.min(seeds as usize) {
                scope.spawn(|| {
                    loop {
                        let seed = next.fetch_add(1, Ordering::Relaxed);
                        if seed > seeds {
                            break;
                        }
                        let result = experiment(seed);
                        results.lock().expect("no run panicked").push((seed, result));
                    }
                });
            }
        });
        let mut results = results.into_inner().expect("no run panicked");
        results.sort_by_key(|(seed, _)| *seed);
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

/// Runs one tool experiment with every seed and picks the first success.
fn perform(
    options: &Options,
    name: &str,
    experiment: &ToolExperiment,
) -> Result<(Vec<ToolRun>, usize), Box<dyn Error>> {
    let runs = options.repeat(options.seeds, |seed| experiment.run(seed));
    let chosen = runs
        .iter()
        .position(|run| run.failure.is_none())
        .ok_or_else(|| format!("{name}: no seed succeeded: {:?}", runs[0].failure))?;
    Ok((runs, chosen))
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse()?;
    let start = Instant::now();

    let abstract_h = abstraction::experiment();
    let (runs, chosen) = perform(&options, "abstract", &abstract_h)?;
    let metadata = report::abstraction(&abstract_h, &runs, chosen);
    options.save("abstract", &runs[chosen].trajectory, &metadata)?;

    let place_c = placement::experiment(&abstract_h, &runs[chosen]);
    let (runs, chosen) = perform(&options, "place", &place_c)?;
    let metadata = report::placement(&place_c, &runs, chosen);
    options.save("place", &runs[chosen].trajectory, &metadata)?;

    let snap = SnapExperiment::new();
    let runs = options.repeat(options.snap_seeds, |seed| snap.run(seed));
    let chosen = runs
        .iter()
        .position(|run| run.failure.is_none())
        .ok_or_else(|| format!("snap: no seed succeeded: {:?}", runs[0].failure))?;
    let metadata = report::snap(&snap, &runs, chosen);
    options.save("snap", &runs[chosen].trajectory, &metadata)?;

    println!("done in {:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
