//! Check the same car, arms and gantry as the film. Use a hierarchy of
//! triangle boxes so the hollow body and the apertures stay hollow.
use super::*;
use apm_geom::Mesh;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
struct Bounds(V, V);
impl Bounds {
    fn union(self, b: Self) -> Self {
        Self(self.0.min(b.0), self.1.max(b.1))
    }
    fn at(self, p: V) -> Self {
        Self(self.0 + p, self.1 + p)
    }
    fn meets(self, b: Self) -> bool {
        (self.1 - b.0).min(b.1 - self.0).min_element() > 0.0021
    }
}
struct Tree {
    bounds: Bounds,
    children: Option<Box<[Tree; 2]>>,
}
impl Tree {
    fn triangles(mesh: &Mesh) -> Self {
        let mut boxes: Vec<_> = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|tri| {
                let [a, b, c] = tri.map(|i| V::from(mesh.vertices[i as usize].position));
                Bounds(a.min(b).min(c), a.max(b).max(c))
            })
            .collect();
        Self::split(&mut boxes)
    }
    fn split(boxes: &mut [Bounds]) -> Self {
        let bounds = boxes.iter().copied().reduce(Bounds::union).unwrap();
        let children = (boxes.len() > 1).then(|| {
            let axis = (bounds.1 - bounds.0).max_position();
            let mid = boxes.len() / 2;
            boxes.select_nth_unstable_by(mid, |a, b| (a.0 + a.1)[axis].total_cmp(&(b.0 + b.1)[axis]));
            let (a, b) = boxes.split_at_mut(mid);
            Box::new([Self::split(a), Self::split(b)])
        });
        Self { bounds, children }
    }
    fn hits(&self, other: &Tree, delta: V) -> bool {
        if !self.bounds.meets(other.bounds.at(delta)) {
            return false;
        }
        if let Some(children) = &self.children {
            return children.iter().any(|a| other.hits(a, -delta));
        }
        other.children.as_ref().is_none_or(|children| children.iter().any(|a| a.hits(self, -delta)))
    }
}

#[test]
fn service_bay() {
    let parts: Vec<_> = super::super::car::parts()
        .into_iter()
        .map(|(key, mesh)| {
            let u = Unit::new(key, &mesh);
            (u, Tree::triangles(&mesh))
        })
        .collect();
    assert_eq!(parts.len(), 41);
    let mut errors = BTreeMap::new();
    let mut watch = |p: Pose| {
        let mut links = vec![];
        let mut add = |id: usize, l: Link| {
            let axis = (l.b - l.a).normalize_or_zero().abs();
            let half = (V::ONE - axis) * l.width * 0.5;
            links.push((id, Tree { bounds: Bounds(l.a.min(l.b) - half, l.a.max(l.b) + half), children: None }));
        };
        p.frame(|l| add(0, l));
        p.station(|l| add(parts.len(), l));
        for (n, (u, _)) in parts.iter().enumerate().skip(1) {
            let mut held = false;
            p.hand(u, 1., |l| {
                let pad = if u.part == Wheel { V::new(1.3 * u.end - 0.27, 0.31, 0.839 * u.side) } else { u.grip };
                held |= l.a.distance(p.offset(u) + pad) < 1e-4;
                add(n, l);
            });
            if p.loaded && u.travel(p.t) != V::ZERO {
                assert!(held, "unheld {:?} at {}", u.part, p.t);
            }
            if u.part == Wheel {
                // The bank of drivers stays inside this cylinder from the
                // face of the captive screws to the back of its carriage.
                let hub = V::new(u.end * 1.30 + p.rack, 0.31, u.side * 0.82) + u.travel(p.t);
                let stowed = 0.746 * (1. - ramp(u.pickup()[0], 0.393, p.t));
                let axis = V::Z * u.side;
                add(
                    n,
                    Link {
                        a: hub + axis * (0.012 + stowed),
                        b: hub + axis * (0.326 + stowed),
                        width: 0.21,
                        paint: Ivory,
                    },
                );
            }
        }
        let name = |i: usize| {
            if i == parts.len() {
                "test station".to_string()
            } else if i == 0 {
                "frame".to_string()
            } else {
                let u = &parts[i].0;
                format!("{:?} {} {}", u.part, u.end, u.side)
            }
        };
        let record = |a: String, b: String, pos: Bounds, other: Bounds, errors: &mut BTreeMap<_, _>| {
            errors.entry((a, b)).or_insert((p.t, p.body.x, pos, other));
        };
        for (i, (a, shape)) in parts.iter().enumerate() {
            if !p.loaded && i != 0 {
                continue;
            }
            let at = p.offset(a);
            for (j, (b, other)) in parts[..i].iter().enumerate() {
                let pos = p.offset(b);
                if shape.hits(other, pos - at) {
                    record(
                        name(i),
                        "part ".to_owned() + &name(j),
                        shape.bounds.at(at),
                        other.bounds.at(pos),
                        &mut errors,
                    );
                }
            }
            for (owner, tool) in &links {
                if (*owner != i || i == 0) && shape.hits(tool, -at) {
                    record(
                        name(i),
                        "arm ".to_owned() + &name(*owner),
                        shape.bounds.at(at),
                        tool.bounds,
                        &mut errors,
                    );
                }
            }
        }
        for (i, (owner, tool)) in links.iter().enumerate() {
            for (other, b) in &links[..i] {
                if owner == other || !tool.bounds.meets(b.bounds) {
                    continue;
                }
                // Flush joints between sliders and their own guide rails.
                let mid = (tool.bounds.0 + tool.bounds.1) * 0.5;
                let common_rail = [TOP, BOTTOM].into_iter().any(|y| {
                    let fixed = b.bounds.0.y <= y && b.bounds.1.y >= y;
                    fixed && (tool.bounds.0.y - y).abs().min((tool.bounds.1.y - y).abs()) < 0.001
                });
                if common_rail || (mid.y - TOP).abs() < 0.001 || (mid.y - BOTTOM).abs() < 0.001 {
                    continue;
                }
                record(
                    "arm ".to_owned() + &name(*owner),
                    "arm ".to_owned() + &name(*other),
                    tool.bounds,
                    b.bounds,
                    &mut errors,
                );
            }
        }
    };
    let mut loaded = true;
    for tick in 0..=600 {
        let t = tick as f32 / 600.;
        watch(Pose::tour(t, 0., -1., -1.));
        watch(Pose::tour(1., 1., t * 1.5 - 0.25, -1.));
        watch(Pose::tour(1., 1., 1.5, t));
        let pose = Pose::cycle(t);
        if loaded && !pose.loaded {
            // Even the trailing edge of the rack is inside the store.
            assert!(pose.rack - END > 3.11);
        }
        loaded = pose.loaded;
        watch(pose);
    }
    for ((a, b), (t, x, one, two)) in &errors {
        println!("{a} against {b} t={t:.3} x={x:.2} {one:.3?} {two:.3?}");
    }
    assert!(errors.is_empty(), "{} contacts", errors.len());
}
