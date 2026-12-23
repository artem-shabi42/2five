//! Layer-aware collider wrapper and overlap/cast queries.
//!
//! Every query checks layer membership/mask before running any narrow-phase
//! geometry, so single-layer objects on different layers cannot interact while
//! multi-layer colliders/queries hit every covered layer allowed by the masks.

use crate::cast::{ray_vs_circle, ray_vs_obb, ray_vs_rect, Ray, RayHit};
use crate::circle::{circle_circle_contact, Circle};
use crate::layer::LayerFilter;
use crate::overlap::{circle_overlaps_circle, circle_overlaps_obb, circle_overlaps_rect};
use crate::shapes::{Aabb, Obb, Rect};
use crate::sweep::{sweep_circle_vs_circle, sweep_circle_vs_obb, sweep_circle_vs_rect, SweepHit};
use glam::Vec2;

/// Geometry kind of a layer-aware collider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColliderShape {
    Circle(Circle),
    Rect(Rect),
    Obb(Obb),
}

/// A collider carrying explicit layer membership and collision mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    pub shape: ColliderShape,
    pub filter: LayerFilter,
}

impl Collider {
    pub const fn circle(center: Vec2, radius: f32, filter: LayerFilter) -> Self {
        Self {
            shape: ColliderShape::Circle(Circle::new(center, radius)),
            filter,
        }
    }

    pub const fn rect(rect: Rect, filter: LayerFilter) -> Self {
        Self {
            shape: ColliderShape::Rect(rect),
            filter,
        }
    }

    pub const fn obb(obb: Obb, filter: LayerFilter) -> Self {
        Self {
            shape: ColliderShape::Obb(obb),
            filter,
        }
    }

    pub fn aabb(&self) -> Aabb {
        match self.shape {
            ColliderShape::Circle(circle) => {
                Aabb::from_center_half_extents(circle.center, Vec2::splat(circle.radius))
            }
            ColliderShape::Rect(rect) => rect.aabb(),
            ColliderShape::Obb(obb) => obb.aabb(),
        }
    }

    /// Circle overlap test filtered by layer before geometry.
    pub fn overlaps_circle(&self, center: Vec2, radius: f32, query_filter: LayerFilter) -> bool {
        if !self.filter.interacts(query_filter) {
            return false;
        }
        match self.shape {
            ColliderShape::Circle(circle) => {
                circle_overlaps_circle(center, radius, circle.center, circle.radius)
            }
            ColliderShape::Rect(rect) => circle_overlaps_rect(center, radius, &rect),
            ColliderShape::Obb(obb) => circle_overlaps_obb(center, radius, &obb),
        }
    }

    /// Swept-circle test filtered by layer before geometry.
    pub fn sweep_circle(
        &self,
        center: Vec2,
        radius: f32,
        displacement: Vec2,
        query_filter: LayerFilter,
    ) -> Option<SweepHit> {
        if !self.filter.interacts(query_filter) {
            return None;
        }
        match self.shape {
            ColliderShape::Circle(circle) => {
                sweep_circle_vs_circle(center, radius, displacement, circle.center, circle.radius)
            }
            ColliderShape::Rect(rect) => sweep_circle_vs_rect(center, radius, displacement, &rect),
            ColliderShape::Obb(obb) => sweep_circle_vs_obb(center, radius, displacement, &obb),
        }
    }

    /// Ray cast filtered by layer before geometry.
    pub fn cast_ray(&self, ray: &Ray, query_filter: LayerFilter) -> Option<RayHit> {
        if !self.filter.interacts(query_filter) {
            return None;
        }
        match self.shape {
            ColliderShape::Circle(circle) => ray_vs_circle(ray, circle.center, circle.radius),
            ColliderShape::Rect(rect) => ray_vs_rect(ray, &rect),
            ColliderShape::Obb(obb) => ray_vs_obb(ray, &obb),
        }
    }

    /// Circle-vs-collider contact filtered by layer before geometry.
    ///
    /// The returned normal points from the query circle toward the collider,
    /// matching [`circle_circle_contact`], and `depth` is positive while
    /// overlapping.
    pub fn circle_contact(
        &self,
        center: Vec2,
        radius: f32,
        query_filter: LayerFilter,
    ) -> Option<crate::circle::CircleContact> {
        if !self.filter.interacts(query_filter) {
            return None;
        }
        match self.shape {
            ColliderShape::Circle(circle) => {
                circle_circle_contact(center, radius, circle.center, circle.radius)
            }
            ColliderShape::Rect(rect) => {
                let contact = crate::overlap::circle_obb_contact(center, radius, &rect.to_obb())?;
                Some(crate::circle::CircleContact {
                    normal: -contact.normal,
                    depth: contact.depth,
                })
            }
            ColliderShape::Obb(obb) => {
                let contact = crate::overlap::circle_obb_contact(center, radius, &obb)?;
                Some(crate::circle::CircleContact {
                    normal: -contact.normal,
                    depth: contact.depth,
                })
            }
        }
    }
}

/// Overlap query returning sorted collider indices allowed by layer.
pub fn query_overlap_circle(
    colliders: &[Collider],
    center: Vec2,
    radius: f32,
    filter: LayerFilter,
) -> Vec<usize> {
    let mut hits: Vec<usize> = colliders
        .iter()
        .enumerate()
        .filter(|(_, collider)| collider.overlaps_circle(center, radius, filter))
        .map(|(index, _)| index)
        .collect();
    hits.sort_unstable();
    hits
}

/// Nearest ray hit among layer-eligible colliders. Ties prefer lower indices.
pub fn query_cast_ray(
    colliders: &[Collider],
    ray: &Ray,
    filter: LayerFilter,
) -> Option<(usize, RayHit)> {
    let mut best: Option<(usize, RayHit)> = None;
    for (index, collider) in colliders.iter().enumerate() {
        let Some(hit) = collider.cast_ray(ray, filter) else {
            continue;
        };
        let better = match best {
            None => true,
            Some((best_index, best_hit)) => {
                hit.distance < best_hit.distance - 1.0e-6
                    || ((hit.distance - best_hit.distance).abs() <= 1.0e-6 && index < best_index)
            }
        };
        if better {
            best = Some((index, hit));
        }
    }
    best
}
