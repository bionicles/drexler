//! A cutaway at a window corner. Millimetres. The colours show a local
//! scalar spring calculation, separate from the car's crash calculation.
use crate::{
    Frame,
    ease::ramp,
    library::Kits,
    service::Bench,
    shot::{Orbit, Shot, Viewport},
    story::Status,
    timeline::Cues,
};
use apm_geom::Paint::*;
use glam::{Affine3A, IVec3, Vec3};

const STEP: f32 = 5. * std::f32::consts::FRAC_1_SQRT_2;
const D: f32 = 0.43;
const LOST: [IVec3; 2] = [IVec3::new(-1, -1, 0), IVec3::ZERO];

#[derive(Clone)]
pub(super) struct Corner {
    span: [f32; 2],
    bars: Vec<([Vec3; 2], f32)>,
}

impl Corner {
    pub fn new(cues: &Cues) -> Self {
        let mut nodes: Vec<IVec3> = Vec::new();
        let mut edges = Vec::new();
        for z in -1..=0 {
            for y in -5..=6 {
                for x in -7..=8 {
                    if (x > 0 && y > 0) || (x + y + z) % 2 != 0 {
                        continue;
                    }
                    let p = IVec3::new(x, y, z);
                    for (i, &q) in nodes.iter().enumerate() {
                        if (p - q).length_squared() == 2 {
                            edges.push([i, nodes.len()]);
                        }
                    }
                    nodes.push(p);
                }
            }
        }
        // Clamp the ends. At equilibrium each free node takes the mean
        // displacement of its neighbours. Compare the two equilibria.
        let solve = |broken: bool| {
            let mut adj = vec![Vec::new(); nodes.len()];
            for &[a, b] in &edges {
                if broken && [nodes[a], nodes[b]] == LOST {
                    continue;
                }
                adj[a].push(b);
                adj[b].push(a);
            }
            let mut u: Vec<_> = nodes.iter().map(|n| n.x as f32).collect();
            for _ in 0..300 {
                for (i, n) in nodes.iter().enumerate() {
                    if (-6..8).contains(&n.x) {
                        u[i] = adj[i].iter().map(|&j| u[j]).sum::<f32>() / adj[i].len() as f32;
                    }
                }
            }
            u
        };
        let [whole, broken] = [false, true].map(solve);
        let bars = edges
            .into_iter()
            .map(|[a, b]| {
                let change = (broken[a] - broken[b]).abs() - (whole[a] - whole[b]).abs();
                ([a, b].map(|i| nodes[i].as_vec3() * STEP), change)
            })
            .collect();
        Self { span: [cues.start("holds"), cues.end("holds")], bars }
    }

    pub fn draw(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Option<Status> {
        let [a, b] = self.span;
        let f = (t - a) / (b - a);
        if !(0.15..1.02).contains(&f) {
            return None;
        }
        let v = Vec3::new;
        let lost = LOST.map(|p| p.as_vec3() * STEP);
        let center = lost[0] * 0.5;
        let start = Shot::new(center + Vec3::Z * 0.215, v(0.19, 0.12, 0.08), [0.; 2], [0.; 2]);
        let end = Shot::new(center, v(11.6, 6.6, 2.), [19., 24.], [13., 14.]);
        let shot = start.blend(&end, ramp(0.15, 0.51, f));
        let (eye, camera, _) = shot.frame(view, orbit);
        out.camera = camera;
        out.nanometres = 0.;
        let mut bench = Bench { out, kits, base: Affine3A::from_translation(-eye) };
        let gone = ramp(0.63, 0.69, f);
        for &(pair, extra) in &self.bars {
            let [x, y] = pair;
            if pair == lost {
                if gone < 0.99 {
                    bench.rod(x, y, D * (1. - gone), if f > 0.59 { Coral } else { Frame });
                }
            } else {
                let load = extra * gone;
                let paint = if load > 0.095 {
                    Coral
                } else if load > 0.036 {
                    Mustard
                } else if x.z < 0. && y.z < 0. {
                    Slate
                } else {
                    Frame
                };
                bench.rod(x, y, D, paint);
            }
        }
        // Leave the last strips in place beside the cut.
        for i in 0..9 {
            bench.block(v(-10.5 - i as f32 * 1.6, 0., 0.31), v(1.56, 35., 0.18), Skin);
        }
        let legend = if f < 0.59 {
            vec![("Frame", "5 mm × 0.43 mm"), ("Skin", "skin")]
        } else if gone < 0.5 {
            vec![("Coral", "missing strut")]
        } else {
            vec![("Mustard", "more load"), ("Coral", "largest increase")]
        };
        Some(Status {
            place: if f < 0.59 { "Window corner" } else { "Calculated · spring model" }.into(),
            legend,
            view_width: f64::from(0.002 * (camera.fov_y * 0.5).tan() * view.aspect * camera.focus),
            hertz: None,
            parallel: None,
            clock: 1.,
            style: None,
            idle: false,
        })
    }
}

#[test]
fn load_moves_to_the_adjacent_members() {
    let corner = Corner::new(&crate::timeline::Timeline::load().cues());
    assert!(corner.bars.iter().all(|([a, b], _)| (a.distance(*b) - 5.).abs() < 1e-5));
    assert!(corner.bars.iter().any(|(p, d)| p.contains(&Vec3::ZERO) && *d > 0.095));
}
