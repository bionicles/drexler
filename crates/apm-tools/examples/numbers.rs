//! Prints the figures that the narration quotes, for the car.
use apm_core::{BuildPlan, Design, Factory, energy, heat, material::MATERIALS, mill};

fn main() {
    let library = apm_tools::load_library();
    let car = &library.kits.products[0];
    let volume = |index: u8| car.volumes.iter().find(|(id, _)| *id == index).map(|(_, volume)| *volume);
    let volumes = MATERIALS.iter().filter_map(|m| Some((m.id, volume(m.id as u8)?, None))).collect();
    let design = Design { name: car.name.clone(), length: f64::from(car.length), volumes };
    let plan = BuildPlan::new(&design, Factory::demo());
    println!("{}: {:.0} kg, {:.2e} atoms, {:.2e} microblocks", car.name, plan.mass, plan.atoms, plan.blocks);
    let whole = energy::BONDING_PER_KG * plan.mass;
    println!("heat of bonding: {:.2e} J", whole);
    for (name, seconds) in [("30 s", 30.0), ("an hour", 3600.0), ("a day", 86_400.0)] {
        println!("in {name}: {:.3e} W", heat::load(plan.mass, seconds));
    }
    println!(
        "mills to keep that up: {:.2e} kg at 30 s, {:.2e} kg at a day",
        plan.mass * mill::self_mass_time() / 30.0,
        plan.mass * mill::self_mass_time() / 86_400.0
    );
    println!("water evaporated: {:.0} kg", heat::water_evaporated() * plan.mass);
    let slab = heat::Slab::default();
    let power = heat::power_density();
    println!(
        "packed mills: {power:.2e} W/m3, {:?}, total {:.1} K, pumping {:.1e}",
        slab.rise(power),
        slab.rise(power).total(),
        slab.pumping(power)
    );
}
