//! Turns finished runs into metadata.

use std::f64::consts::PI;

use apm_md::covalent::SurrogateBond;
use apm_md::metadata::{
    Census, CensusEntry, Cut, Event, Failure, Layer, LayerAlternative, LayerCounts, LayerTheory, LayerTool,
    Metadata, Product, Pull, Reliability, SlowerRuns, TipStiffness,
};
use apm_md::molecules::Formula;
use apm_md::potential;
use apm_md::scenario::etch::{self, EtchExperiment, EtchRun, GAS_CARBONS, Tally};
use apm_md::scenario::layer::tools::TRIAL_SPEED;
use apm_md::scenario::layer::{self, Encounter, Surrounding};
use apm_md::scenario::peel::{self, PeelExperiment, PeelRun, Resistance, Way};
use apm_md::scenario::placement::GERMANIUM;
use apm_md::scenario::snap::{self, RELEASE_GAP, SnapExperiment, SnapRun};
use apm_md::scenario::stiffness::{Measured, Stiffness};
use apm_md::scenario::tool_run::{self, TOOL_SPEED, ToolExperiment, ToolRun};
use apm_md::scenario::{COMMON_CAVEATS, TEMPERATURE};
use apm_md::traj::Trajectory;
use apm_md::units::{BOLTZMANN, NANONEWTON};

use crate::ToolOutcome;

/// The parts of the metadata that differ between scenarios.
struct Story<'a> {
    title: &'a str,
    description: String,
    thermostat: &'a str,
    time_step: f64,
    dispersion_cutoff: f64,
    seed: u64,
    trajectory: &'a Trajectory,
    tool_speed: Option<f64>,
    reliability: Reliability,
    events: Vec<(&'a str, Option<usize>)>,
    energy: f64,
    reaction: &'a str,
    surrogate_bonds: Vec<SurrogateBond>,
    surrogates: Vec<String>,
    caveats: Vec<String>,
}

impl Story<'_> {
    fn into_metadata(self) -> Metadata {
        let events = self
            .events
            .into_iter()
            .filter_map(|(name, frame)| Some(Event { name: name.into(), frame: frame? }))
            .collect();
        let caveats = COMMON_CAVEATS.map(String::from).into_iter().chain(self.caveats).collect();
        Metadata {
            title: self.title.into(),
            description: self.description,
            potential: potential::NAME.into(),
            citation: potential::CITATION.into(),
            temperature_k: TEMPERATURE,
            thermostat: self.thermostat.into(),
            time_step_fs: self.time_step,
            dispersion_cutoff_angstrom: self.dispersion_cutoff,
            frame_dt_fs: self.trajectory.frame_dt_fs.into(),
            frame_count: self.trajectory.frame_count(),
            atom_count: self.trajectory.atom_count(),
            tool_speed_m_per_s: self.tool_speed,
            seed: self.seed,
            reliability: Some(self.reliability),
            events,
            reaction_energy_ev: round(self.energy, 3),
            reaction: self.reaction.into(),
            reaction_energy_kt: round(self.energy / (BOLTZMANN * TEMPERATURE), 1),
            surrogate_bonds: self.surrogate_bonds,
            surrogates: self.surrogates,
            caveats,
            cuts: Vec::new(),
            container_radius_angstrom: None,
            pulls: Vec::new(),
            census: None,
            layer: None,
            tip_stiffness: None,
            slower: Vec::new(),
        }
    }
}

fn round(x: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (x * scale).round() / scale
}

fn reliability<'a>(criterion: &str, outcomes: impl Iterator<Item = (u64, &'a Option<String>)>) -> Reliability {
    let (mut runs, mut failures) = (0, Vec::new());
    for (seed, failure) in outcomes {
        runs += 1;
        failures.extend(failure.iter().map(|reason| Failure { seed, reason: reason.clone() }));
    }
    let successes = runs - failures.len();
    Reliability {
        criterion: criterion.into(),
        runs,
        successes,
        success_fraction: successes as f64 / runs as f64,
        failures,
    }
}

const BOND_CRITERION: &str = "At the end, the bonds of the whole system are exactly the starting \
    bonds minus the one meant to break plus the one meant to form.";

const DISPERSION_CAVEAT: &str = "Dispersion is a sum over atom pairs with AIREBO parameters, which \
    were fitted to graphite and hydrocarbons. For bulk diamond they imply a Hamaker constant of \
    8.8e-19 J, three times the 3.0e-19 J that Lifshitz theory gives, so the adhesion energy and \
    the pull are overestimated, by up to that factor.";

/// What a fast tool does and does not show, given the time the reacting atoms were in reach of
/// each other over all runs.
fn speed_caveat(experiment: &ToolExperiment, runs: usize) -> String {
    // Attempts of a thermally activated reaction, fs⁻¹, and how many successes have to be expected
    // for a 95 % chance to see at least one.
    const ATTEMPTS: f64 = 0.01;
    const EXPECTED: f64 = 3.0;
    let time = runs as f64 * experiment.time_in_reach();
    let barrier = BOLTZMANN * TEMPERATURE * (ATTEMPTS * time / EXPECTED).ln();
    format!(
        "The tool moves at {TOOL_SPEED} m/s so that the event fits in picoseconds. Proposed \
         machines would move at millimetres to centimetres per second. That cuts both ways: the \
         bonds have far more time to settle, and so has every unwanted reaction. In the {runs} runs \
         the reacting atoms are within reach for only {:.0} ps in all, so an unwanted reaction \
         would have shown up only if its barrier were below about {barrier:.2} eV. Success here \
         does not show that slow tools are free of such reactions.",
        time / 1000.0
    )
}

fn alignment_caveat() -> String {
    "The handle is positioned perfectly; the success fraction reflects thermal motion only.".into()
}

fn tip_stiffness(experiment: &ToolExperiment, runs: &[ToolRun], chosen: usize) -> TipStiffness {
    let tidy = |m: Measured| Measured { value: round(m.value, 1), error: round(m.error, 1) };
    let Stiffness { sideways, vertical } = experiment.stiffness(runs);
    TipStiffness {
        method: format!(
            "thermal: k_B T divided by the mean square displacement of the atom relative to the \
             handle, per axis, in the free frames of all {} runs; the error is from the scatter \
             between runs. at_rest: the force on the atom when it is held 0.03 Å to either side \
             and everything but the handle relaxes. The softness is real: for the small \
             model tool (CH3)3C-C≡CH with its methyl groups held, density functional theory gives \
             9.9 N/m sideways and this potential 11.3 N/m.",
            runs.len()
        ),
        atom: experiment.tip,
        free_frames: experiment.free_frames(),
        thermal: Stiffness { sideways: tidy(sideways), vertical: tidy(vertical) },
        recording: experiment.stiffness_in(&runs[chosen]).map(|k| round(k, 1)),
        at_rest: experiment.stiffness_at_rest().map(|k| round(k, 1)),
    }
}

/// Metadata for the hydrogen abstraction runs.
pub fn abstraction(experiment: &ToolExperiment, runs: &[ToolRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    let metadata = Story {
        title: "Hydrogen abstraction from diamond C(111):H",
        description: "An ethynyl radical (-C≡C•) on a diamondoid tool descends on one hydrogen \
            of a passivated diamond surface, bonds to it, and carries it away, leaving a radical \
            site. Only the handle's path is prescribed."
            .into(),
        thermostat: tool_run::THERMOSTAT,
        time_step: tool_run::TIME_STEP,
        dispersion_cutoff: tool_run::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: Some(TOOL_SPEED),
        reliability: reliability(BOND_CRITERION, runs.iter().map(|r| (r.seed, &r.failure))),
        events: vec![("h_transfer", run.formed.max(run.broken))],
        energy: experiment.reaction_energy(run),
        reaction: "tool-C≡C• + H-C(111) → tool-C≡C-H + •C(111)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![speed_caveat(experiment, runs.len()), alignment_caveat()],
    }
    .into_metadata();
    Metadata { tip_stiffness: Some(tip_stiffness(experiment, runs, chosen)), ..metadata }
}

/// Metadata for the carbon placement runs.
pub fn placement(
    experiment: &ToolExperiment,
    runs: &[ToolRun],
    slow: &[(f64, ToolRun)],
    chosen: usize,
) -> Metadata {
    let run = &runs[chosen];
    let energy = experiment.reaction_energy(run);
    let slower = slow.chunk_by(|(a, _), (b, _)| a == b).map(|same| SlowerRuns {
        tool_speed_m_per_s: same[0].0,
        reliability: reliability(BOND_CRITERION, same.iter().map(|(_, r)| (r.seed, &r.failure))),
    });
    let metadata = Story {
        title: "Placing a carbon dimer on a radical site of diamond C(111)",
        description: "On the slab left by the abstraction, a second tool brings a C₂ group to \
            the radical site. Its outer carbon bonds to the surface, and withdrawing the tool \
            breaks its softer bond to the payload. The placed group, -C≡C•, keeps one unpaired \
            electron for the next step. Only the handle's path is prescribed."
            .into(),
        thermostat: tool_run::THERMOSTAT,
        time_step: tool_run::TIME_STEP,
        dispersion_cutoff: tool_run::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: Some(TOOL_SPEED),
        reliability: reliability(BOND_CRITERION, runs.iter().map(|r| (r.seed, &r.failure))),
        events: vec![("payload_bonded", run.formed), ("tool_released", run.broken)],
        energy,
        reaction: "tool-C≡C• + •C(111) → tool• + •C≡C-C(111)",
        surrogate_bonds: experiment.surrogate_bonds.clone(),
        surrogates: vec![format!(
            "The tool's apex atom is carbon standing in for germanium. Its bond to the payload is \
             a C-C bond with {} of the energy, moved out to {} Å and stretched by {}, so that it is \
             softer and gives way at a lower force. The energy comes from published calculations of \
             just this bond, the length from microwave spectra, the stretch from the stiffness in \
             our own density functional calculation. The mass and the angular terms are still \
             those of carbon.",
            GERMANIUM.strength, GERMANIUM.length, GERMANIUM.stretch,
        )],
        caveats: vec![
            speed_caveat(experiment, runs.len()),
            alignment_caveat(),
            format!(
                "The bond that forms is hardly stronger than the one that breaks: the step gives off \
                 only {:.2} eV. It goes the right way because the tool's bond gives way at a lower \
                 force, and only as long as the tool pulls. The margin depends on the breaking \
                 forces, which are calculated and have not been measured.",
                -energy
            ),
        ],
    }
    .into_metadata();
    Metadata { tip_stiffness: Some(tip_stiffness(experiment, runs, chosen)), slower: slower.collect(), ..metadata }
}

/// Metadata for the nanoblock runs.
pub fn snap(experiment: &SnapExperiment, runs: &[SnapRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    Story {
        title: "Two diamond nanoblocks snapping together",
        description: format!(
            "Two hydrogen-passivated diamond prisms are released at rest {RELEASE_GAP} Å apart \
             with their C(111):H faces parallel. Dispersion alone pulls them into contact, where \
             they settle at a mean gap of {:.2} Å between the facing hydrogen planes.",
            run.settled_gap
        ),
        thermostat: snap::THERMOSTAT,
        time_step: snap::TIME_STEP,
        dispersion_cutoff: snap::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: None,
        reliability: reliability(
            "The faces meet and stay together, and no covalent bond changes.",
            runs.iter().map(|r| (r.seed, &r.failure)),
        ),
        events: vec![("contact", run.contact)],
        energy: experiment.adhesion_energy(run),
        reaction: "two separate blocks → two blocks in contact (adhesion energy)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![
            DISPERSION_CAVEAT.into(),
            "The blocks are hexagonal prisms, not cubes, because every side of a prism can be a \
             stable, unreconstructed C(110):H face."
                .into(),
            "The heat bath on the outer bilayers also exerts a drag on the blocks. It slows the \
             approach a little and damps the bounce after first contact within picoseconds; free \
             blocks in vacuum would keep bouncing for much longer."
                .into(),
        ],
    }
    .into_metadata()
}

/// Resistance to one way of parting the blocks, from any number of runs at one speed.
fn pull(way: Way, speed: f64, area: f64, runs: &[&Resistance]) -> Pull {
    // Points of the curve that are kept, one for about a quarter of an ångström.
    const KEEP_EVERY: usize = 3;
    let mean = Resistance::mean(runs);
    let (peak_at, peak) = mean.peak();
    let range = |value: fn(&Resistance) -> f64| {
        let values = runs.iter().map(|run| value(run));
        [values.clone().fold(f64::INFINITY, f64::min), values.fold(f64::NEG_INFINITY, f64::max)]
            .map(|x| round(x, 2))
    };
    Pull {
        way: match way {
            Way::Straight => "straight: the whole face at once, force on the grip".into(),
            Way::FromEdge => "from the edge: turned about the far edge, force at the lifting edge".into(),
        },
        speed_m_per_s: speed,
        runs: runs.len(),
        peak_nn: round(peak, 2),
        mean_peak_nn: round(runs.iter().map(|run| run.peak().1).sum::<f64>() / runs.len() as f64, 2),
        peak_range_nn: range(|run| run.peak().1),
        // One nanonewton on a square nanometre is a gigapascal.
        peak_pressure_gpa: round(peak / area, 2),
        peak_at_angstrom: round(peak_at, 2),
        work_ev: round(mean.work, 2),
        work_range_ev: range(|run| run.work),
        curve: mean.curve.iter().step_by(KEEP_EVERY).map(|&(at, pull)| [round(at, 2), round(pull, 3)]).collect(),
    }
}

/// Metadata for the runs that take the nanoblocks apart. `still` holds the resistance to each way
/// without heat or haste.
pub fn peel(
    experiment: &PeelExperiment,
    runs: &[PeelRun],
    still: &[(Way, Resistance)],
    chosen: usize,
) -> Metadata {
    let run = &runs[chosen];
    let area = experiment.area();
    let mut pulls = Vec::new();
    for (way, resistance) in still {
        for speed in peel::SPEEDS {
            let alike = runs.iter().filter(|r| r.way == *way && r.speed == speed);
            let alike: Vec<_> = alike.map(|r| &r.resistance).collect();
            pulls.push(pull(*way, speed, area, &alike));
        }
        pulls.push(pull(*way, 0.0, area, &[resistance]));
    }
    let peak = |way: Way| {
        let of_way = still.iter().position(|(w, _)| *w == way).expect("both ways were tried");
        pulls[of_way * (peel::SPEEDS.len() + 1)].peak_nn
    };
    let (edge, straight) = (peak(Way::FromEdge), peak(Way::Straight));
    let metadata = Story {
        title: "Two diamond nanoblocks opened like a book",
        description: format!(
            "The two blocks that snapped together are taken apart again. The lower one is \
             anchored; a rigid grip on the top of the upper one turns it about its far bottom \
             edge until the joint gapes, then lifts it away. Pulled off straight, the same \
             contact of {area:.2} nm² resists with up to {straight:.1} nN; opened from the edge, \
             the lifting edge needs at most {edge:.1} nN, {:.2} of that.",
            edge / straight,
        ),
        thermostat: peel::THERMOSTAT,
        time_step: peel::TIME_STEP,
        dispersion_cutoff: peel::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: Some(run.speed),
        reliability: reliability(
            "The blocks end up out of each other's reach, and no covalent bond changes. The runs \
             pulled off straight and those at other speeds count, too.",
            runs.iter().map(|r| (r.seed, &r.failure)),
        ),
        events: vec![("opens", run.opens), ("apart", run.apart)],
        energy: experiment.separation_energy(),
        reaction: "two blocks in contact → two separate blocks (energy of separation)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![
            DISPERSION_CAVEAT.into(),
            "Opening from the edge does not make the contact weaker. These blocks are so small and \
             stiff that they do not bend, so the gain is that of a lever: the force at the edge is \
             about half as large and moves about twice as far. It is the same for contacts \
             from 0.8 to 3 nm across. Only parts that bend can be peeled with a force that hardly \
             grows with their area."
                .into(),
            "The force from the edge is the torque about the far edge divided by the width of the \
             face. The grip also holds the far edge in place, which takes another force there."
                .into(),
            format!(
                "The lifting edge and the grip move at {} m/s so that the event fits in picoseconds. \
                 Proposed machines would move at millimetres to centimetres per second. The table \
                 of pulls has a second speed and, as speed zero, a series of relaxed structures \
                 without thermal motion.",
                run.speed
            ),
            "The faces are clean, flat, saturated with hydrogen and in vacuum, and the grip is \
             perfectly aligned and does not yield. A grip that yields would let the blocks jump \
             apart once the pull is past its peak."
                .into(),
        ],
    }
    .into_metadata();
    Metadata { pulls, ..metadata }
}

/// Kinds of molecules in the census: a name, and which formulas it covers.
type Kind = (&'static str, fn(&Formula) -> bool);

const KINDS: [Kind; 9] = [
    ("C2H2", |f| is(f, 2, 2)),
    ("CH4", |f| is(f, 1, 4)),
    ("C2H4", |f| is(f, 2, 4)),
    ("C2H6", |f| is(f, 2, 6)),
    ("CH3", |f| is(f, 1, 3)),
    ("other, up to C4", |f| {
        (1..=GAS_CARBONS).contains(&f.carbons) && !KINDS[..5].iter().any(|(_, covers)| covers(f))
    }),
    ("larger", |f| f.carbons > GAS_CARBONS),
    ("H2", |f| is(f, 0, 2)),
    ("H", |f| is(f, 0, 1)),
];

fn is(formula: &Formula, carbons: usize, hydrogens: usize) -> bool {
    *formula == Formula { carbons, hydrogens }
}

fn picoseconds(frame: usize) -> f64 {
    round(frame as f64 * etch::FRAME_INTERVAL / 1000.0, 3)
}

fn census(run: &EtchRun) -> Census {
    let entry = |tally: &Tally| CensusEntry {
        time_ps: picoseconds(tally.frame),
        carbon_in_gas: round(tally.carbon_in_gas(), 3),
        counts: KINDS.iter().map(|(_, covers)| tally.formulas.iter().filter(|f| covers(f)).count()).collect(),
    };
    let last = &run.census[run.census.len() - 1];
    let mut products: Vec<Product> = Vec::new();
    // Equal formulas are neighbours, because molecules are listed by formula.
    for same in last.formulas.chunk_by(|a, b| a == b) {
        products.push(Product { formula: same[0].to_string(), count: same.len() });
    }
    Census {
        criterion: format!(
            "Atoms belong to one molecule if they are joined by bonds that exist in most of the \
             frames within 50 fs. Carbon counts as gas once it is in a molecule of at most \
             {GAS_CARBONS} carbon atoms; 'larger' includes what is left of the block."
        ),
        carbon_atoms: last.carbon(|_| true),
        kinds: KINDS.iter().map(|(name, _)| (*name).into()).collect(),
        entries: run.census.iter().map(entry).collect(),
        products,
        carbon_in_acetylene: round(last.carbon_share(|f| is(f, 2, 2)), 3),
        carbon_in_methane: round(last.carbon_share(|f| is(f, 1, 4)), 3),
    }
}

/// Metadata for the etching runs.
pub fn etch(experiment: &EtchExperiment, runs: &[EtchRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    let census = census(run);
    let percent = |share: f64| format!("{:.0} %", 100.0 * share);
    let gas = percent(run.census[run.census.len() - 1].carbon_in_gas());
    let acetylene = percent(census.carbon_in_acetylene);
    let methane = percent(census.carbon_in_methane);
    let lowest_and_highest = |covers: fn(&Formula) -> bool| {
        let shares = runs.iter().map(|r| r.census[r.census.len() - 1].carbon_share(covers));
        let lowest = shares.clone().fold(f64::INFINITY, f64::min);
        let highest = shares.fold(f64::NEG_INFINITY, f64::max);
        format!("{:.0} to {:.0} %", 100.0 * lowest, 100.0 * highest)
    };
    let duration = experiment.duration / 1000.0;
    // Atoms per nm³ and gigapascals.
    let density = experiment.hydrogens as f64 / (4.0 / 3.0 * PI * (experiment.radius / 10.0).powi(3));
    let pressure = run.pressure * NANONEWTON * 100.0;
    let cuts = run.stretches.iter().skip(1).map(|stretch| Cut {
        frame: run.recorded(stretch.start).expect("the stretch is recorded"),
        time_ps: picoseconds(stretch.start),
    });
    let recorded = |frame: Option<usize>| frame.and_then(|f| run.recorded(f));
    let metadata = Story {
        title: "A damaged diamond nanoblock turns to gas in hot hydrogen",
        description: format!(
            "A diamond block of {} carbon atoms with one corner wrecked by a burst of heat sits \
             in a closed container of hydrogen at {:.0} K. Over {duration:.0} ps, {gas} of its \
             carbon ends up in molecules of at most {GAS_CARBONS} carbon atoms: {acetylene} of \
             all carbon as acetylene and {methane} as methane. No reaction is prescribed. The \
             recording shows {} short stretches of the whole.",
            census.carbon_atoms,
            experiment.temperature,
            run.stretches.len(),
        ),
        thermostat: etch::THERMOSTAT,
        time_step: etch::TIME_STEP,
        dispersion_cutoff: etch::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: None,
        reliability: reliability(
            "At the end, at least half of the carbon is in molecules of at most four carbon atoms.",
            runs.iter().map(|r| (r.seed, &r.failure)),
        ),
        events: vec![
            ("first_molecule", recorded(run.first_molecule)),
            ("quarter_gone", recorded(run.quarter_gone)),
            ("half_gone", recorded(run.half_gone)),
        ],
        energy: run.energy,
        reaction: "damaged block + H₂ → the final mixture (covalent energy, both relaxed)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![
            format!(
                "Hotter, far denser and far quicker than a real device. Reactors that turn coal into \
                 acetylene in a hydrogen arc let it react at about 1800 to 3300 K and 1 bar for \
                 one or two milliseconds (US patent 4588850). Here the hydrogen is at {:.0} K and holds \
                 {density:.0} atoms per nm³ at a pressure of about {pressure:.1} GPa, some {:.0} \
                 times as much, and it has {duration:.0} ps. A dense gas also favours large molecules \
                 and methane over acetylene.",
                experiment.temperature,
                round(pressure * 1e4, -3),
            ),
            "Diamond is not stable at this temperature: the block loses its lattice before a \
             quarter of it is gone, so most of what turns to gas is a hot disordered carbon \
             cluster. Diamond etched by atomic hydrogen in real reactors is at 1000 to 1300 K and \
             loses nanometres to about a micrometre an hour."
                .into(),
            "There are no electrons, ions or light. A real arc keeps splitting hydrogen into \
             atoms; here the gas starts as H₂, and the few free atoms come from the heat alone."
                .into(),
            format!(
                "The census is taken in the hot gas and not after cooling. The radicals in it would \
                 react on, and slow cooling would turn acetylene into soot, which is why real \
                 plants quench the gas. With {} seeds, the share of the carbon in acetylene at the end \
                 was {}, that in methane {}.",
                runs.len(),
                lowest_and_highest(|f| is(f, 2, 2)),
                lowest_and_highest(|f| is(f, 1, 4)),
            ),
            "REBO2 was fitted to hydrocarbons and carbon near their rest shapes, not to reaction \
             rates at thousands of kelvin. The kinds of molecules are plausible; the rates and \
             exact shares are not measurements."
                .into(),
            format!(
                "The recording has cuts, listed under `cuts`: it shows {:.1} ps of {duration:.0} ps. The \
                 census covers all of it.",
                run.trajectory.frame_count() as f64 * etch::FRAME_INTERVAL / 1000.0,
            ),
            format!(
                "The damage was made by a simulated thermal spike that knocked {} carbon atoms \
                 out; those are left out here. It leaves {} carbon atoms without four neighbours.",
                experiment.knocked_out,
                experiment.misfits(),
            ),
            "The container is an ideal wall that reacts with nothing. Nothing is let in or taken \
             out, so products can react again."
                .into(),
        ],
    }
    .into_metadata();
    Metadata {
        temperature_k: experiment.temperature,
        reaction_energy_kt: round(run.energy / (BOLTZMANN * experiment.temperature), 1),
        cuts: cuts.collect(),
        container_radius_angstrom: Some(experiment.radius),
        census: Some(census),
        ..metadata
    }
}

/// Metadata for the layer. `apart` is by how much its two halves differ where they meet, Å.
pub fn layer(trajectory: &Trajectory, mut built: Layer, apart: f64) -> Metadata {
    built.tools_summary = tools_summary(&built.tools);
    built.alternatives = alternatives();
    built.theory = theory();
    let LayerCounts { take, lay, give } = built.counts;
    let total = take + lay + give;
    let (tries, right) = built.products.iter().fold((0, 0), |sum, p| (sum.0 + p.tries, sum.1 + p.right));
    let energy: f64 = built.steps.iter().map(|s| s.energy_ev).sum();
    let mut metadata = Story {
        title: "One layer of diamond, pair by pair",
        description: format!(
            "A C(111):H surface that repeats every {:.2} by {:.2} nm gets one more layer: {lay} pairs of \
             carbon in {total} encounters, one frame each. {take} take a hydrogen off, {lay} set down C₂ and \
             {give} give a hydrogen, {:.2} encounters per pair. The first row grows out of a single pair, \
             every other row along the one before, and the last one closes the gap. Every frame is a \
             relaxed structure.",
            built.cell_angstrom[0] / 10.0,
            built.cell_angstrom[1] / 10.0,
            total as f64 / lay as f64,
        ),
        thermostat: "Langevin (BAOAB) on all free atoms for 0.5 ps at 300 K after every encounter, between two \
            relaxations. The frames show the relaxed structures.",
        time_step: 0.25,
        dispersion_cutoff: 7.0,
        seed: 1,
        trajectory,
        tool_speed: None,
        reliability: reliability("Unused.", std::iter::empty()),
        events: Vec::new(),
        energy,
        reaction: "surface + free atoms → surface one layer higher + free atoms",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: layer_caveats(tries, right, apart),
    }
    .into_metadata();
    metadata.reliability = None;
    metadata.layer = Some(built);
    metadata
}

/// What the tool runs mean for the sequence.
fn tools_summary(tools: &[LayerTool]) -> String {
    let sum = |count: fn(&LayerTool) -> usize| tools.iter().map(count).sum::<usize>();
    let laid: Vec<&LayerTool> = tools.iter().filter(|t| t.step.starts_with("lay")).collect();
    let lay = |count: fn(&LayerTool) -> usize| laid.iter().map(|t| count(t)).sum::<usize>();
    let mut text = format!(
        "{} runs with a tool at {TRIAL_SPEED} m/s, in {} different ways. In {} runs the tool did its own part, \
         and in {} all bonds were those of the lattice afterwards. C₂ was to be laid in {} of the runs: the tool \
         handed it over in {}, and in {} it also bonded to its neighbours as it should. So no tool has been shown \
         to do the sequence of this recording. The tool that gives hydrogen did not even work on the open \
         surface, so its failures say nothing about the places where it was tried.",
        sum(|t| t.runs),
        tools.len(),
        sum(|t| t.handed_over),
        sum(|t| t.right),
        lay(|t| t.runs),
        lay(|t| t.handed_over),
        lay(|t| t.right),
    );
    let measured: Vec<f64> = laid.iter().filter_map(|t| t.nearest_neighbor_angstrom).collect();
    if let Some(nearest) = measured.iter().copied().min_by(f64::total_cmp) {
        text += &format!(
            " In the {} ways of laying where it was measured, the upper carbon came no nearer than {nearest:.2} Å \
             to a neighbour. What keeps it \
             there, a barrier of the potential or the stiffness of the group, and whether it would be the same for \
             real atoms, has not been examined.",
            measured.len()
        );
    }
    text
}

/// What came of one way of doing one encounter with a tool: for every seed the failure of the tool
/// and what then differed from the lattice.
pub fn layer_tool(
    surrounding: Surrounding,
    encounter: &Encounter,
    course: String,
    runs: &[ToolOutcome],
) -> LayerTool {
    let mut outcomes: Vec<String> = runs
        .iter()
        .map(|ToolOutcome { failure, faults, .. }| match failure {
            None if faults.is_empty() => "the tool did its part; all bonds as in the lattice".into(),
            None => format!("the tool did its part; {}", faults.join("; ")),
            // The hydrogen counts as gone in `faults` even if it is not.
            Some(failure) if encounter.kind == layer::Kind::Take => {
                format!("the tool failed: {failure}; the hydrogen is still on the surface")
            }
            Some(failure) => format!("the tool failed: {failure}; {}", faults.join("; ")),
        })
        .collect();
    outcomes.sort();
    outcomes.dedup();
    LayerTool {
        surrounding: format!("{surrounding:?}"),
        step: format!("{:?} {:?}", encounter.kind, encounter.carbon).to_lowercase(),
        course,
        tool_speed_m_per_s: TRIAL_SPEED,
        runs: runs.len(),
        handed_over: runs.iter().filter(|r| r.failure.is_none()).count(),
        right: runs.iter().filter(|r| r.failure.is_none() && r.faults.is_empty()).count(),
        nearest_neighbor_angstrom: runs
            .iter()
            .filter_map(|r| r.nearest)
            .min_by(f64::total_cmp)
            .map(|r| round(r, 2)),
        outcome: outcomes.join(" | "),
    }
}

/// Sequences that were tried in the small cell of the first trials and not used.
fn alternatives() -> Vec<LayerAlternative> {
    let entry = |surrounding: &str, steps: &[&str], outcome: &str| LayerAlternative {
        surrounding: surrounding.into(),
        steps: steps.iter().map(|s| s.to_string()).collect(),
        outcome: outcome.into(),
    };
    vec![
        entry(
            "RowStart, Corner",
            &["take H off S", "lay C₂ leaning 30 degrees", "give H to B"],
            "Three encounters per pair, with the open bonds at the edge left open. No tool, cell of 6 by 6 \
             places. A row of 5 pairs next to a finished row was tried 3 times. Once all 5 pairs ended with the \
             bonds of the lattice except for edge atoms that pair up until the next row comes; once a wrong bond \
             healed by the end of the row; once the last two pairs stayed wrong. A whole layer was not tried.",
        ),
        entry(
            "Corner",
            &[
                "take H off S",
                "lay C₂ upright",
                "give H to A, on the open edge",
                "give H to B, on top",
                "take the edge H off A of the finished row, which then bonds to B",
                "take the edge H off A of the pair before, which then bonds to B",
                "give that H back",
            ],
            "Seven encounters, with C₂ laid upright as the tool can do it here. No tool, cell of 6 by 6 places. A \
             search through sequences of up to six encounters found the first six; the seven were then done once \
             more and ended right. The hydrogens have not been taken or given by a tool. After the fifth, the \
             second bond to a neighbour did not form by itself in 3 runs of 25 ps at 300 K.",
        ),
    ]
}

/// Energies of single steps, from `scripts/layer_steps.py`. The last pair was not calculated.
fn theory() -> Vec<LayerTheory> {
    vec![
        LayerTheory {
            surrounding: "Alone".into(),
            reaction: "(CH3)3C• + •C≡CH → (CH3)3C-C≡CH, with the outer hydrogens held as in the crystal".into(),
            potential_ev: -5.135,
            theory_ev: -5.379,
        },
        LayerTheory {
            surrounding: "Corner".into(),
            reaction: "the surface with both hydrogens gone + HC≡CH → the surface with the pair in place, as \
                clusters of 8 and 10 carbons. Before, the two open bonds at the edge have paired up, at 1.80 Å in \
                density functional theory and 1.83 Å in this potential. This potential also has a state in which \
                they stay apart; from there it gives -6.285 eV"
                .into(),
            potential_ev: -5.096,
            theory_ev: -5.131,
        },
    ]
}

fn layer_caveats(tries: usize, right: usize, apart: f64) -> Vec<String> {
    vec![
        "NO TOOL IS PRESENT IN ANY FRAME. Each encounter is replaced by its product: a hydrogen is removed, a \
         hydrogen is added 1.15 Å from its carbon, or C₂ is put next to the surface. This shows which bonds the \
         products settle into. It does not show that a tool can bring them there."
            .into(),
        "C₂ is put down leaning by 20 to 35 degrees towards the pairs that are there already, with a hydrogen at \
         its far end in place of the tool, and that hydrogen is then deleted. Upright, the group stays upright."
            .into(),
        format!(
            "Every pair was tried several times, with other random velocities and other leans, and the first try \
             that ended with the bonds of diamond was kept: {right} of {tries} did. The recording is a choice of \
             successes."
        ),
        "The first pair turns freely about its one bond to the surface. It was turned to a side from which the \
         second pair can bond to it. In a smaller cell, 144 combinations of that direction and of the lean of the \
         second pair were tried without a tool, and 3 ended right; the directions and the lean used here come \
         from there."
            .into(),
        format!(
            "The two halves of the layer were computed at the same time. The second begins with the ideal \
             structure after five rows, which is what the first half ends with, to {apart:.3} Å."
        ),
        "Nothing here says how fast a reaction is. Half a picosecond per encounter shows only reactions with next \
         to no barrier. In a mill, states with open bonds last many orders of magnitude longer, and side reactions \
         that are not seen here have time to happen."
            .into(),
        "The atoms below the old surface take part but are not recorded. A search for bonds in the recording \
         therefore finds bonds between neighbouring S, 2.52 Å apart, that do not exist."
            .into(),
        "The potential has no electron spin. How it treats open bonds next to each other, as at every edge here, \
         has been compared with density functional theory in one place only, see `theory`."
            .into(),
    ]
}

/// One line for the console.
pub fn summary(metadata: &Metadata) -> String {
    let reliability = metadata.reliability.as_ref();
    let worked = reliability.map_or(String::new(), |r| format!(" {}/{} succeeded,", r.successes, r.runs));
    let events: Vec<String> = metadata.events.iter().map(|e| format!("{} @ {}", e.name, e.frame)).collect();
    format!(
        "{} atoms, {} frames, seed {},{worked} ΔE = {:.3} eV ({:.0} kT), {}",
        metadata.atom_count,
        metadata.frame_count,
        metadata.seed,
        metadata.reaction_energy_ev,
        metadata.reaction_energy_kt,
        events.join(", "),
    )
}
