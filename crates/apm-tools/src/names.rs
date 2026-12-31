//! What things in a picture are called.

use apm_scene::{
    frame::MeshId,
    library::{Kits, Library},
};

/// What each mesh is.
pub fn names(library: &Library) -> Vec<String> {
    let mut names: Vec<_> = (0..library.assets.meshes.len()).map(|mesh| format!("mesh {mesh}")).collect();
    let mut name = |mesh: MeshId, what: &str| names[mesh.0 as usize] = format!("{what} ({})", mesh.0);
    let Kits { fixtures: f, arms, sticks, cubes, mill, products, .. } = &library.kits;
    let single = [
        (f.frame, "frame"),
        (f.shutter, "shutter"),
        (f.table, "table"),
        (f.ledge, "ledge"),
        (f.door, "door"),
        (f.dock, "dock"),
        (f.pusher, "pusher"),
        (f.mosaic[0], "mosaic"),
        (f.mosaic[1], "mosaic"),
        (f.shell[0], "shell"),
        (f.shell[1], "shell"),
        (f.press[0], "press"),
        (f.press[1], "pad"),
        (f.passed[0], "chambers gone by"),
        (f.passed[1], "chambers gone by"),
        (f.room, "room"),
        (f.bare, "bare chamber"),
        (f.afar[0], "bare chamber afar"),
        (f.afar[1], "table afar"),
        (f.front, "front"),
        (f.sleeve[0], "hoop"),
        (f.sleeve[1], "cloth"),
        (f.sleeve[2], "lid of the sleeve"),
        (sticks[0], "stick"),
        (sticks[1], "stick"),
        (mill.bulkhead, "bulkhead"),
        (mill.slab, "slab"),
        (mill.tool, "tool"),
        (mill.bearing, "bearing"),
    ];
    single.into_iter().for_each(|(mesh, what)| name(mesh, what));
    let parts = [
        (&mill.rotor, "rotor"),
        (&mill.axle, "axle"),
        (&mill.drum, "drum"),
        (&mill.roller[0], "roller"),
        (&mill.roller[1], "roller"),
        (&mill.hub, "wheel for takers"),
        (&mill.sprocket, "sprocket"),
    ];
    for (part, what) in parts {
        part.meshes.iter().for_each(|mesh| name(*mesh, what));
    }
    for (block, rails) in f.fitted {
        name(block, "slotted block");
        rails.into_iter().for_each(|mesh| name(mesh, "rails"));
    }
    for arm in arms {
        [arm.foot, arm.turret, arm.upper, arm.fore, arm.hand].into_iter().for_each(|mesh| name(mesh, "arm"));
    }
    for cubes in cubes {
        name(cubes.full, "cube");
        name(cubes.cut, "cut cube");
    }
    for product in products {
        for block in product.blocks.iter().flatten() {
            name(block.mesh, &format!("block of the {}", product.id));
            block.parts.iter().flatten().for_each(|part| name(part.mesh, "piece of a block"));
        }
    }
    names
}
