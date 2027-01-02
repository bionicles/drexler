//! The car opened for service. Use the delivered contour, but cut it at
//! module boundaries instead of at the builder's cubical carrier cells.
//! The instruments and packs inside are simplified envelopes in metres.
use super::{Groups, Part::*, collect};
use apm_geom::{Detail, Mesh, Paint as P, Shape, products::service_surfaces};
use glam::Vec3 as V;

pub(super) fn parts() -> Groups {
    let v = V::new;
    let mut groups = Groups::new();
    let [shell, rim] = service_surfaces();
    let mut hull = Mesh::of(&shell, Detail::light(0.038));
    // Wheel wells go straight through the sides. Keep the central floor.
    let well = |p: V| (p.x.abs() - 1.3).hypot(p.y - 0.31) - 0.366;
    // Subdivide before clipping to the curved arches. The contourer
    // may have reduced a whole flat side to two triangles.
    for side in [-1., 1.] {
        for i in -9..=9 {
            hull = hull.divided(|p| p.x - side * (1.30 + i as f32 * 0.042), None);
        }
    }
    // The glass stops short of the roof rails. Keep both the central
    // hoop and the pillars between the doors in the grown shell.
    for (axis, cuts) in [
        (0, &[-1.91, -1.79, -1.76, -1.34, -1.25, -0.91, -0.47, -0.36, 0.765, 0.94, 1.02, 1.66, 1.74, 1.86][..]),
        (1, &[0.29, 0.4, 0.49, 0.60, 0.72, 0.8, 0.86, 1.04][..]),
        (2, &[-0.65, -0.63, -0.50, -0.48, -0.46, -0.22, 0.22, 0.46, 0.48, 0.50, 0.63, 0.65][..]),
    ] {
        for cut in cuts {
            hull = hull.divided(|p| p[axis] - cut, None);
        }
    }
    // Mark the inside of the circular cut before sorting. Retesting
    // midpoints against the curve would leave teeth on the arch.
    hull = hull.divided(well, Some(P::Frame as u8));
    collect(&mut groups, &hull, |p, zone| {
        let z = p.z.abs();
        let side = p.z.signum() as i32;
        let end = p.x.signum() as i32;
        let split = (p.x + 0.40).signum() as i32;
        let pillar = (-0.47..-0.36).contains(&p.x);
        if (zone == P::Frame && z > 0.48) || ((-0.91..0.94).contains(&p.x) && z < 0.63 && p.y < 0.29) {
            return None;
        }
        Some(if !pillar && (-0.91..0.765).contains(&p.x) && z > 0.65 && (0.40..1.04).contains(&p.y) {
            if p.y > 0.8 { ((Pane, split, side), P::Window) } else { ((Door, split, side), P::Skin) }
        } else if !pillar && z < 0.46 && p.y > 0.86 && (-1.25..0.94).contains(&p.x) {
            ((Pane, split, 0), P::Window)
        } else if z < 0.46 && p.y > 0.60 && ((-1.76..-1.34).contains(&p.x) || (1.02..1.66).contains(&p.x)) {
            ((Lid, end, 0), P::Skin)
        } else if (1.74..1.86).contains(&p.x) && (0.22..0.50).contains(&z) && p.y > 0.49 {
            ((Lamp, 1, side), P::Lamp)
        } else if (-1.91..-1.79).contains(&p.x) && z < 0.50 && p.y > 0.72 {
            ((Lamp, -1, 0), P::Lamp)
        } else {
            ((Body, 0, 0), P::Skin)
        })
    });
    let wheel = Mesh::of(&rim, Detail::light(0.012));
    let solid = |s: Shape, p| Mesh::of(&[s.painted(p)], Detail::light(0.022));
    let panel = |at: V, half: V, paint| solid(Shape::span(at - half, at + half, 0.009), paint);
    // Exposed webs behind the wheel wells and across the ends of
    // the passenger compartment. They ride with the skin at every scale.
    let body = groups.get_mut(&(Body, 0, 0)).unwrap();
    // A single web above the pack. The renderer shades its underside
    // too, so two patterns would cross when seen at a shallow angle.
    let floor = apm_geom::Aabb { min: v(-0.88, 0.35, -0.72), max: v(0.88, 0.39, 0.72) };
    body.append(&Mesh::cuboid(floor, P::Frame, &[]).facing(&[V::Y]));
    for sign in [-1., 1.] {
        body.append(&panel(v(0.88 * sign, 0.505, 0.), v(0.021, 0.316, 0.69), P::Frame));
        body.append(&panel(v(0., 0.296, sign * 0.72), v(0.903, 0.078, 0.043), P::Frame));
        for end in [-1., 1.] {
            // Leave the centre open for withdrawing the motor.
            let arch = Shape::rod(V::Z, 0.378, 0.026, 0.008)
                .minus(Shape::rod(V::Z, 0.246, 0.06, 0.))
                .at(v(end * 1.30, 0.31, sign * 0.50))
                .clipped(apm_geom::Aabb { min: v(-1.70, 0.226, -0.63), max: v(1.70, 0.69, 0.63) });
            body.append(&solid(arch, P::Frame));
        }
    }
    for side in [-1, 1] {
        let s = side as f32;
        let seat = Shape::union([
            Shape::span(v(-0.31, 0.44, -0.21), v(0.248, 0.55, 0.21), 0.04),
            Shape::span(v(-0.32, 0.49, -0.21), v(-0.196, 0.95, 0.21), 0.05),
        ])
        .at(v(0., 0., s * 0.31));
        groups.insert((Seat, 0, side), solid(seat, P::Cushion));
        groups.insert((Harness, 0, side), panel(v(0., 0.325, s * 0.588), v(0.82, 0.024, 0.026), P::Conductor));
        groups.insert((Guard, 0, side), panel(v(0., 0.28, s * 0.865), v(0.84, 0.074, 0.016), P::Skin));
        for end in [-1, 1] {
            let e = end as f32;
            let axle = v(1.3 * e, 0.31, 0.);
            let mut tire = wheel.clone();
            tire.translate(axle + V::Z * s * 0.735);
            groups.insert((Wheel, end, side), tire);
            let motor = Shape::rod(V::Z, 0.116, 0.146, 0.018).at(axle + V::Z * s * 0.26);
            groups.insert((Motor, end, side), solid(motor, P::Motor));
            groups
                .insert((Guard, end, side), panel(v(e * 1.776, 0.39, s * 0.762), v(0.081, 0.082, 0.024), P::Skin));
        }
    }
    groups.insert((Controls, 0, 1), panel(v(0.53, 0.63, 0.), v(0.206, 0.076, 0.49), P::Computer));
    for i in 0..6 {
        groups.insert(
            (Battery, i, 0),
            panel(v(-0.715 + 0.286 * i as f32, 0.26, 0.), v(0.134, 0.074, 0.534), P::Battery),
        );
    }
    groups
}

#[test]
fn service_skin_and_removable_panels() {
    use apm_core::body::PARTS;
    let groups = parts();
    for spec in PARTS {
        if spec.name == "Brake bank" {
            continue; // The two proposed banks are on the demonstration stand.
        }
        let matching = groups.iter().filter(|&(&(part, end, _), _)| match part {
            Wheel => "Wheel", Door => "Door", Pane => "Glazing",
            Lid if end > 0 => "Bonnet", Lid => "Boot",
            Motor => "Motor", Battery => "Battery", Seat => "Seat",
            Controls => "Controls and sensors", Harness => "Harness", Guard => "Guard",
            Lamp => "Lamp", _ => "",
        } == spec.name);
        assert_eq!(matching.clone().count(), spec.count, "{}", spec.name);
        for (&(part, end, side), mesh) in matching {
            for vertex in &mesh.vertices {
                let paint = P::ALL[vertex.paint[0] as usize];
                if part == Wheel && paint == P::Ivory {
                    continue;
                }
                assert_eq!(paint as u8, spec.kind as u8, "{part:?}");
                let V { x, y, z } = V::from(vertex.position);
                let on_panel = match part {
                    Door | Pane if side != 0 => {
                        z * side as f32 > 0.649
                            && (0.399..1.041).contains(&y)
                            && if end > 0 { (-0.361..0.766).contains(&x) } else { (-0.911..-0.469).contains(&x) }
                    }
                    Pane => z.abs() < 0.461 && y > 0.859 && !(-0.469..-0.361).contains(&x),
                    Lid => z.abs() < 0.461 && y > 0.599 && x.abs() > 1.019,
                    Guard => z.abs() > 0.73 && y < 0.48,
                    _ => true,
                };
                assert!(on_panel, "{part:?} at {x}, {y}, {z}");
            }
        }
    }
    // Probe both quarters, wings, centre pillars and roof rails. Merely
    // keeping the triangle count would miss turning skin into open web.
    let body = &groups[&(Body, 0, 0)];
    for side in [-1., 1.] {
        for (x, y, z) in [(-1.32, 0.81, 0.69), (1.17, 0.69, 0.66), (-0.415, 0.75, 0.75), (0., 1.16, 0.5)] {
            assert!(
                body.vertices.iter().any(|v| {
                    let p = V::from(v.position);
                    v.paint[0] == P::Skin as u8
                        && (p.x - x).abs() < 0.08
                        && (p.y - y).abs() < 0.11
                        && p.z * side > z
                }),
                "missing skin near {x} on side {side}"
            );
        }
    }
}
