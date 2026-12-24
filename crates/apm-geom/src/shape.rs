//! Signed-distance shapes and the operations that combine them.
//!
//! A field is negative inside, positive outside, and changes by at most about one unit per unit of
//! distance. Fields need not be exact distances, but overestimates confuse the mesher's pruning.

use std::sync::Arc;

use glam::{Mat3, Vec2, Vec3};

use crate::Paint;

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// Smallest corner.
    pub min: Vec3,
    /// Largest corner.
    pub max: Vec3,
}

impl Aabb {
    /// Contains nothing; the identity for [`Aabb::union`].
    pub const EMPTY: Self = Self { min: Vec3::INFINITY, max: Vec3::NEG_INFINITY };

    /// Box from centre and half-size.
    pub fn centered(center: Vec3, half: Vec3) -> Self {
        Self { min: center - half, max: center + half }
    }
    /// Midpoint.
    pub fn center(&self) -> Vec3 {
        0.5 * (self.min + self.max)
    }
    /// Full size.
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }
    /// Whether nothing is inside.
    pub fn is_empty(&self) -> bool {
        self.min.cmpge(self.max).any()
    }
    /// Smallest box containing both.
    pub fn union(self, other: Self) -> Self {
        Self { min: self.min.min(other.min), max: self.max.max(other.max) }
    }
    /// Overlap of both.
    pub fn intersect(self, other: Self) -> Self {
        Self { min: self.min.max(other.min), max: self.max.min(other.max) }
    }
    /// Whether all of `other` is inside.
    pub fn contains(&self, other: &Self) -> bool {
        self.min.cmple(other.min).all() && self.max.cmpge(other.max).all()
    }
    /// Grown by `margin` on every side.
    pub fn grow(self, margin: f32) -> Self {
        Self { min: self.min - margin, max: self.max + margin }
    }
    /// Signed distance to the surface.
    pub fn distance(&self, p: Vec3) -> f32 {
        let q = (p - self.center()).abs() - 0.5 * self.size();
        q.max(Vec3::ZERO).length() + q.max_element().min(0.0)
    }
    /// The eight corners.
    pub fn corners(&self) -> [Vec3; 8] {
        std::array::from_fn(|i| {
            let pick = |bit: usize, axis: usize| if i >> bit & 1 == 1 { self.max[axis] } else { self.min[axis] };
            Vec3::new(pick(0, 0), pick(1, 1), pick(2, 2))
        })
    }
}

/// A solid region of space, cheap to clone and combine.
#[derive(Clone)]
pub struct Shape {
    field: Arc<dyn Fn(Vec3) -> f32 + Send + Sync>,
    bounds: Aabb,
    /// Whether it fills its bounds: an upright box with sharp edges.
    cuboid: bool,
}

/// A shape with something to paint it with.
#[derive(Clone)]
pub struct Solid {
    /// Where it is.
    pub shape: Shape,
    /// What it looks like, and, for products, which block kind it is.
    pub paint: Paint,
    /// Regions of this solid that are something else, later ones on top. Unlike separate solids they
    /// share one surface, so the boundary has no gaps.
    pub decals: Vec<(Shape, Paint)>,
}

impl Solid {
    /// Repaints the part inside `region`.
    pub fn decal(mut self, region: Shape, paint: Paint) -> Self {
        self.decals.push((region, paint));
        self
    }
    /// What the solid is made of at a point inside it.
    pub fn paint_at(&self, p: Vec3) -> Paint {
        self.decals
            .iter()
            .rev()
            .find(|(region, _)| region.distance(p) < 0.0)
            .map_or(self.paint, |(_, paint)| *paint)
    }
}

impl Shape {
    /// A shape from any field, with a box known to contain it.
    pub fn new(bounds: Aabb, field: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> Self {
        Self { field: Arc::new(field), bounds, cuboid: false }
    }

    /// Whether it is an upright box with sharp edges, the same as its bounds.
    pub fn is_cuboid(&self) -> bool {
        self.cuboid
    }

    /// Signed distance (possibly underestimated) from `p`.
    #[inline]
    pub fn distance(&self, p: Vec3) -> f32 {
        (self.field)(p)
    }

    /// Like [`Shape::distance`], but far away it returns the cheap distance to the bounds.
    #[inline]
    fn lazy_distance(&self, p: Vec3, near: f32) -> f32 {
        let far = self.bounds.distance(p);
        if far > near { far } else { self.distance(p) }
    }

    /// A box that contains the shape.
    pub fn bounds(&self) -> Aabb {
        self.bounds
    }

    /// Outward unit normal by finite differences over `step`.
    pub fn normal(&self, p: Vec3, step: f32) -> Vec3 {
        // Four samples on a tetrahedron do the work of six on the axes.
        const CORNERS: [Vec3; 4] =
            [Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::ONE];
        CORNERS.iter().map(|&c| c * self.distance(p + c * step)).sum::<Vec3>().normalize_or(Vec3::Y)
    }

    // ---- primitives -------------------------------------------------------------------------

    /// Box of half-size `half` with edges rounded to `radius`, centred on the origin.
    pub fn block(half: Vec3, radius: f32) -> Self {
        let inner = Aabb::centered(Vec3::ZERO, half - radius);
        let shape = Self::new(Aabb::centered(Vec3::ZERO, half), move |p| inner.distance(p) - radius);
        Self { cuboid: radius == 0.0, ..shape }
    }

    /// Box spanning two corners, with rounded edges.
    pub fn span(min: Vec3, max: Vec3, radius: f32) -> Self {
        Self::block(0.5 * (max - min), radius).at(0.5 * (min + max))
    }

    /// Sphere on the origin.
    pub fn ball(radius: f32) -> Self {
        Self::new(Aabb::centered(Vec3::ZERO, Vec3::splat(radius)), move |p| p.length() - radius)
    }

    /// Cylinder along the unit vector `axis`, centred on the origin, with edges rounded to `round`.
    pub fn rod(axis: Vec3, radius: f32, half_length: f32, round: f32) -> Self {
        let reach = axis.abs() * half_length + (Vec3::ONE - axis * axis).max(Vec3::ZERO).map_sqrt() * radius;
        Self::new(Aabb::centered(Vec3::ZERO, reach), move |p| {
            let along = p.dot(axis);
            let across = (p - axis * along).length();
            let q = Vec2::new(across - radius + round, along.abs() - half_length + round);
            q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - round
        })
    }

    /// Capsule from `a` to `b` whose radius tapers from `ra` to `rb`.
    pub fn limb(a: Vec3, b: Vec3, ra: f32, rb: f32) -> Self {
        let bounds = Aabb::centered(a, Vec3::splat(ra)).union(Aabb::centered(b, Vec3::splat(rb)));
        let axis = b - a;
        let inverse = axis.length_squared().recip();
        Self::new(bounds, move |p| {
            let t = ((p - a).dot(axis) * inverse).clamp(0.0, 1.0);
            p.distance(a + axis * t) - (ra + (rb - ra) * t)
        })
    }

    /// Ring around `axis`: `major` to the tube centre, tube radius `minor`.
    pub fn ring(axis: Vec3, major: f32, minor: f32) -> Self {
        let reach = (Vec3::ONE - axis * axis).max(Vec3::ZERO).map_sqrt() * major + minor;
        Self::new(Aabb::centered(Vec3::ZERO, reach), move |p| {
            let along = p.dot(axis);
            let across = (p - axis * along).length() - major;
            Vec2::new(across, along).length() - minor
        })
    }

    // ---- placement --------------------------------------------------------------------------

    /// Larger by `margin` on every side.
    pub fn swell(self, margin: f32) -> Self {
        Self::new(self.bounds().grow(margin), move |p| self.distance(p) - margin)
    }

    /// Moved by `offset`.
    pub fn at(self, offset: Vec3) -> Self {
        let bounds = Aabb { min: self.bounds.min + offset, max: self.bounds.max + offset };
        Self { cuboid: self.cuboid, ..Self::new(bounds, move |p| self.distance(p - offset)) }
    }

    /// Rotated about the origin.
    pub fn turned(self, rotation: Mat3) -> Self {
        let bounds = self
            .bounds
            .corners()
            .map(|corner| rotation * corner)
            .into_iter()
            .fold(Aabb::EMPTY, |all, corner| all.union(Aabb { min: corner, max: corner }));
        let inverse = rotation.transpose();
        Self::new(bounds, move |p| self.distance(inverse * p))
    }

    /// Scaled uniformly about the origin.
    pub fn scaled(self, factor: f32) -> Self {
        let bounds = Aabb { min: self.bounds.min * factor, max: self.bounds.max * factor };
        Self::new(bounds, move |p| self.distance(p / factor) * factor)
    }

    /// Together with its mirror image across the plane through the origin normal to `axis` (a unit
    /// basis vector). The shape should lie on the positive side.
    pub fn mirrored(self, axis: Vec3) -> Self {
        let flip = Vec3::ONE - 2.0 * axis;
        let image = Aabb { min: self.bounds.min * flip, max: self.bounds.max * flip };
        let image = Aabb { min: image.min.min(image.max), max: image.min.max(image.max) };
        Self::new(self.bounds.union(image), move |p| {
            let side = p.dot(axis);
            self.distance(if side < 0.0 { p * flip } else { p })
        })
    }

    /// `count` copies evenly spaced around `axis` through the origin.
    pub fn around(self, axis: Vec3, count: usize) -> Self {
        Self::union((0..count).map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / count as f32;
            self.clone().turned(Mat3::from_axis_angle(axis, angle))
        }))
    }

    // ---- combination ------------------------------------------------------------------------

    /// Everything in any of `shapes`.
    pub fn union(shapes: impl IntoIterator<Item = Self>) -> Self {
        let shapes: Vec<Self> = shapes.into_iter().collect();
        let bounds = shapes.iter().fold(Aabb::EMPTY, |all, shape| all.union(shape.bounds));
        Self::new(bounds, move |p| {
            shapes.iter().fold(f32::INFINITY, |best, shape| best.min(shape.lazy_distance(p, best)))
        })
    }

    /// Union with `other`, blended over a distance `blend`.
    pub fn melt(self, other: Self, blend: f32) -> Self {
        let bounds = self.bounds.union(other.bounds).grow(0.25 * blend);
        Self::new(bounds, move |p| smooth_min(self.distance(p), other.distance(p), blend))
    }

    /// Overlap with `other`.
    pub fn and(self, other: Self) -> Self {
        let bounds = self.bounds.intersect(other.bounds);
        Self::new(bounds, move |p| self.distance(p).max(other.distance(p)))
    }

    /// With `other` removed.
    pub fn minus(self, other: Self) -> Self {
        Self::new(self.bounds, move |p| {
            let kept = self.distance(p);
            kept.max(-other.lazy_distance(p, kept.abs()))
        })
    }

    /// Only the part inside `region`.
    pub fn clipped(self, region: Aabb) -> Self {
        let bounds = self.bounds.intersect(region);
        Self::new(bounds, move |p| self.distance(p).max(region.distance(p)))
    }

    /// Grown (or, if negative, shrunk) by `amount`.
    pub fn inflated(self, amount: f32) -> Self {
        Self::new(self.bounds.grow(amount), move |p| self.distance(p) - amount)
    }

    /// The layer of the given `thickness` just inside the surface.
    pub fn shell(self, thickness: f32) -> Self {
        let inner = self.clone().inflated(-thickness);
        self.minus(inner)
    }

    /// Painted.
    pub fn painted(self, paint: impl Into<Paint>) -> Solid {
        Solid { shape: self, paint: paint.into(), decals: Vec::new() }
    }
}

/// Polynomial smooth minimum over a blend distance `k`.
pub fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    let h = (1.0 - (a - b).abs() / k).max(0.0);
    a.min(b) - 0.25 * h * h * k
}

/// Polynomial smooth maximum over a blend distance `k`.
pub fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    -smooth_min(-a, -b, k)
}

/// Makes solids disjoint: where two overlap, the later one wins.
pub fn layered(solids: Vec<Solid>) -> Vec<Solid> {
    let shapes: Vec<Shape> = solids.iter().map(|solid| solid.shape.clone()).collect();
    solids
        .into_iter()
        .enumerate()
        .map(|(index, solid)| {
            let bounds = solid.shape.bounds();
            let above: Vec<Shape> = shapes[index + 1..]
                .iter()
                .filter(|other| !other.bounds.intersect(bounds).is_empty())
                .cloned()
                .collect();
            match above.is_empty() {
                true => solid,
                false => Solid { shape: solid.shape.minus(Shape::union(above)), ..solid },
            }
        })
        .collect()
}

/// Component-wise square root, missing from glam.
trait MapSqrt {
    fn map_sqrt(self) -> Self;
}

impl MapSqrt for Vec3 {
    fn map_sqrt(self) -> Self {
        Self::new(self.x.sqrt(), self.y.sqrt(), self.z.sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primitives_have_the_right_sign_and_bounds() {
        let shapes = [
            Shape::block(Vec3::new(1.0, 2.0, 3.0), 0.2),
            Shape::ball(1.0),
            Shape::rod(Vec3::Y, 0.5, 2.0, 0.1),
            Shape::limb(-Vec3::X, Vec3::X, 0.5, 0.2),
        ];
        for shape in shapes {
            assert!(shape.distance(Vec3::ZERO) < 0.0);
            for corner in shape.bounds().grow(0.01).corners() {
                assert!(shape.distance(corner) > 0.0);
            }
        }
    }

    #[test]
    fn layering_makes_solids_disjoint() {
        let solids = layered(vec![
            Shape::ball(1.0).painted(Paint::Ivory),
            Shape::ball(1.0).at(Vec3::X * 0.5).painted(Paint::Coral),
        ]);
        let shared = Vec3::X * 0.6;
        assert!(solids[0].shape.distance(shared) > 0.0);
        assert!(solids[1].shape.distance(shared) < 0.0);
    }
}
