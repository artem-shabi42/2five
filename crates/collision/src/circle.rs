//! Circle primitives and circle-circle contact helpers.

use glam::Vec2;

/// A circle in the world XZ plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub const fn new(center: Vec2, radius: f32) -> Self {
        Self { center, radius }
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        self.center.distance_squared(point) <= self.radius * self.radius
    }
}

/// Contact information for two overlapping circles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircleContact {
    /// Unit normal pointing from circle A toward circle B.
    pub normal: Vec2,
    /// Penetration depth (positive when overlapping).
    pub depth: f32,
}

/// Compute the contact between two circles, if they overlap strictly.
pub fn circle_circle_contact(
    a_center: Vec2,
    a_radius: f32,
    b_center: Vec2,
    b_radius: f32,
) -> Option<CircleContact> {
    let delta = b_center - a_center;
    let radius_sum = a_radius + b_radius;
    let distance_sq = delta.length_squared();
    if distance_sq >= radius_sum * radius_sum {
        return None;
    }
    let distance = distance_sq.sqrt();
    let normal = if distance > 1.0e-6 {
        delta / distance
    } else {
        Vec2::X
    };
    Some(CircleContact {
        normal,
        depth: radius_sum - distance,
    })
}
