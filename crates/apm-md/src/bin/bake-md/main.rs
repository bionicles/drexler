//! Bakes the mechanosynthesis scenarios into `web/assets/md/`.
//!
//! ```text
//! cargo run --release --bin bake-md -- [--only NAME]... [--out DIR] [--threads N]
//!     [--seeds N] [--slow-seeds N] [--snap-seeds N] [--peel-seeds N] [--etch-seeds N]
//!     [--layer-tries N] [--stages DIR] [--film FILE]
//! ```
//!
//! The names are `abstract`, `place`, `snap`, `peel`, `etch`, `layer`, `layer-tools`, `ridges` and `lay`; without
//! `--only` all are baked. `peel` starts from the end of the `snap.apmt` found in the output folder.
//! `layer` takes about 45 minutes with 6 threads. It writes every state to the folder given by
//! `--stages` and goes on from there when it is started again. `layer-tools` runs a tool in some
//! places of the layer, keeps the outcome in the same folder, and writes `layer` again with it.
//!
//! Every experiment is repeated with seeds `1..=N` (the larger ones run with fewer). The first
//! successful run is written out, and the success statistics over all runs go into its metadata.

mod report;

use std::error::Error;
use std::fs;
use std::io::Write;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

use apm_md::metadata::{LayerTool, Metadata};
use apm_md::scenario::etch::EtchExperiment;
use apm_md::scenario::layer::growth::{self, HALF, Stage};
use apm_md::scenario::layer::tools::{self, TRIAL_SPEED, Trial};
use apm_md::scenario::layer::{self, State, record};
use apm_md::scenario::peel::{self, PeelExperiment, SPEEDS, Way};
use apm_md::scenario::snap::SnapExperiment;
use apm_md::scenario::tool_run::{SLOWER, ToolExperiment, ToolRun};
use apm_md::scenario::{abstraction, placement};
use apm_md::scenario::{laying, ridges};
use apm_md::traj::Trajectory;

/// Everything there is to bake, in this order.
const NAMES: [&str; 9] = ["abstract", "place", "snap", "peel", "etch", "layer", "layer-tools", "ridges", "lay"];

/// What came of one run of a trial.
struct ToolOutcome {
    /// Which trial.
    trial: usize,
    /// What the tool did wrong.
    failure: Option<String>,
    /// How the surface differs from the lattice.
    faults: Vec<String>,
    /// See [`tools::nearest_neighbor`].
    nearest: Option<f64>,
}

struct Options {
    /// What to bake; everything if empty.
    only: Vec<String>,
    out: PathBuf,
    seeds: u64,
    slow_seeds: u64,
    snap_seeds: u64,
    peel_seeds: u64,
    etch_seeds: u64,
    layer_tries: usize,
    stages: PathBuf,
    film: Option<PathBuf>,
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
            layer_tries: 3,
            stages: std::env::temp_dir().join("apm-layer"),
            film: None,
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
                "--layer-tries" => options.layer_tries = value.parse()?,
                "--stages" => options.stages = value.into(),
                "--film" => options.film = Some(value.into()),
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

/// One half of the layer: goes on from the stages found in the file `name`, and adds to it.
fn grow_half(options: &Options, name: &str, range: Range<usize>) -> Result<Vec<Stage>, String> {
    let groups = layer::sequence();
    let path = options.stages.join(name);
    let mut stages: Vec<Stage> = Vec::new();
    if let Ok(text) = fs::read_to_string(&path) {
        for line in text.lines() {
            stages.push(serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?);
        }
    }
    let (state, start) = match stages.last() {
        Some(last) => (State::restore(&last.after), last.group + 1),
        None => (State::after(&groups[..range.start]), range.start),
    };
    let mut file = fs::OpenOptions::new().create(true).append(true).open(&path).map_err(|e| e.to_string())?;
    let mut failed = None;
    let threads = options.threads.div_ceil(2);
    growth::grow(state, &groups[..range.end], start, options.layer_tries, threads, |new| {
        let lines = new.iter().map(|stage| serde_json::to_string(stage).expect("a stage is plain data") + "\n");
        failed = file.write_all(lines.collect::<String>().as_bytes()).err().or(failed.take());
        println!("layer: pair {} of {}, {:?}", new[0].group + 1, groups.len(), new[0].tries);
        stages.extend_from_slice(new);
    })?;
    failed.map_or(Ok(stages), |e| Err(format!("{}: {e}", path.display())))
}

/// The layer that grows on bare ridges.
fn bake_ridges(options: &Options) -> Result<(), Box<dyn Error>> {
    let (recording, about) = ridges::grow(1, |laid| println!("ridges: {:?}", laid));
    fs::create_dir_all(&options.out)?;
    fs::write(options.out.join("ridges.apmt"), recording.to_bytes())?;
    fs::write(options.out.join("ridges.json"), serde_json::to_string_pretty(&about)? + "\n")?;
    let count = |of: fn(&ridges::Laid) -> usize| about.pairs.iter().filter(|laid| of(laid) > 0).count();
    println!(
        "ridges: {} pairs; a bond is missing after {} of them, and there is a wrong one after {}",
        about.pairs.len(),
        count(|laid| laid.missing),
        count(|laid| laid.wrong)
    );
    Ok(())
}

/// A tool that lays a pair, from what `lay_pair.py` left at `--film`: the film, and next to it what the script printed.
fn bake_lay(options: &Options) -> Result<(), Box<dyn Error>> {
    let path = options.film.as_ref().ok_or("`lay` needs --film")?;
    let read = |path: &Path| fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let said = read(&path.with_extension("").with_extension("").with_extension("txt"))?;
    let supports = said.lines().find_map(|line| line.strip_prefix("the pair belongs on "));
    let supports: [usize; 2] = serde_json::from_str(supports.ok_or("it does not say where the pair belongs")?)?;
    let (recording, events) = laying::read(&read(path)?, supports, FILM_DT)?;
    println!("lay: {} frames, {events:?}", recording.frame_count());
    let about = laying::About { method: laying::METHOD.into(), frame_dt_fs: FILM_DT, events };
    fs::create_dir_all(&options.out)?;
    fs::write(options.out.join("lay.apmt"), recording.to_bytes())?;
    fs::write(options.out.join("lay.json"), serde_json::to_string_pretty(&about)? + "\n")?;
    Ok(())
}

/// Time between two frames of that film, fs.
const FILM_DT: f64 = 10.0;

/// Where the outcome of the tool runs is kept.
const TOOLS: &str = "layer-tools.json";

/// The whole chain, in two halves at the same time, and by how much they differ where they meet, Å.
fn grow_layer(options: &Options) -> Result<(Vec<Stage>, f64), Box<dyn Error>> {
    fs::create_dir_all(&options.stages)?;
    let groups = layer::sequence();
    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(|| grow_half(options, "layer-1.jsonl", 0..HALF));
        let second = grow_half(options, "layer-2.jsonl", HALF..groups.len());
        (first.join().expect("no panic"), second)
    });
    let mut stages = first?;
    let apart = growth::join(&mut stages, &State::after(&groups[..HALF]).snapshot(), second?)?;
    Ok((stages, apart))
}

/// The recording of the layer, with the tool runs in its metadata if there are any.
fn bake_layer(options: &Options) -> Result<(), Box<dyn Error>> {
    let (stages, apart) = grow_layer(options)?;
    let (trajectory, mut built) = record::record(&State::bare().snapshot(), &stages);
    if let Ok(text) = fs::read_to_string(options.stages.join(TOOLS)) {
        built.tools = serde_json::from_str(&text)?;
    }
    options.save("layer", &trajectory, &report::layer(&trajectory, built, apart))
}

/// Single encounters of the layer with the tool present. Writes the layer again with the outcome.
fn bake_layer_tools(options: &Options) -> Result<(), Box<dyn Error>> {
    let (stages, _) = grow_layer(options)?;
    let groups = layer::sequence();
    let trials = tools::trials();
    let ready = options.spread(&trials, |trial| trial.set_up(&groups, &stages));
    let ready: Vec<_> = ready.into_iter().collect::<Result<_, _>>()?;
    let seeds = |(t, trial): (usize, &Trial)| (1..=trial.seeds).map(move |seed| (t, seed));
    let plan: Vec<(usize, u64)> = trials.iter().enumerate().flat_map(seeds).collect();
    let runs = options.spread(&plan, |&(t, seed)| {
        let (state, encounter, experiment) = &ready[t];
        let run = experiment.run_at(seed, TRIAL_SPEED);
        let faults = tools::result(state, encounter, experiment, &run).faults();
        println!("layer-tools: {:?} seed {seed}: {:?}; {}", trials[t], run.failure, faults.join("; "));
        let nearest = tools::nearest_neighbor(state, encounter, experiment, &run);
        ToolOutcome { trial: t, failure: run.failure, faults, nearest }
    });
    let rows = trials.iter().zip(&ready).zip(runs.chunk_by(|a, b| a.trial == b.trial));
    let report: Vec<LayerTool> = rows
        .map(|((trial, (_, encounter, experiment)), runs)| {
            let surrounding = groups[trial.group].surrounding;
            report::layer_tool(surrounding, encounter, trial.course(experiment), runs)
        })
        .collect();
    fs::write(options.stages.join(TOOLS), serde_json::to_string_pretty(&report)? + "\n")?;
    bake_layer(options)
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse()?;
    let start = Instant::now();
    if options.wants("abstract") || options.wants("place") {
        bake_tools(&options)?;
    }
    for (name, bake) in [
        ("snap", bake_snap as fn(&Options) -> _),
        ("peel", bake_peel),
        ("etch", bake_etch),
        ("layer", bake_layer),
        ("ridges", bake_ridges),
        ("lay", bake_lay),
        ("layer-tools", bake_layer_tools),
    ] {
        if options.wants(name) {
            bake(&options)?;
        }
    }
    println!("done in {:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
