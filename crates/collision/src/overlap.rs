//! Overlap tests and circle-vs-box penetration contacts.

use crate::circle::CircleContact;
use crate::shapes::{Obb, Rect};
use glam::Vec2;

/// Strict circle-circle overlap test.
pub fn circle_overlaps_circle(
    a_center: Vec2,
    a_radius: f32,
    b_center: Vec2,
    b_radius: f32,
) -> bool {
    let radius_sum = a_radius + b_radius;
    a_center.distance_squared(b_center) < radius_sum * radius_sum
}

/// Whether a circle overlaps an axis-aligned rectangle.
pub fn circle_overlaps_rect(center: Vec2, radius: f32, rect: &Rect) -> bool {
    let closest = rect.closest_point(center);
    center.distance_squared(closest) < radius * radius
}

/// Whether a circle overlaps an oriented box.
pub fn circle_overlaps_obb(center: Vec2, radius: f32, obb: &Obb) -> bool {
    let local = obb.to_local(center);
    let closest = obb.local_closest_point(local);
    local.distance_squared(closest) < radius * radius
}

/// Contact between a circle and an OBB.
///
/// The normal points from the box toward the circle, and `depth` is the
/// penetration depth to push the circle out along that normal.
pub fn circle_obb_contact(center: Vec2, radius: f32, obb: &Obb) -> Option<CircleContact> {
    let local = obb.to_local(center);
    let closest = obb.local_closest_point(local);
    let delta_local = local - closest;
    let distance_sq = delta_local.length_squared();
    if distance_sq >= radius * radius {
        return None;
    }
    let (ax, ay) = obb.axes();
    if distance_sq > 1.0e-12 {
        let distance = distance_sq.sqrt();
        let local_normal = delta_local / distance;
        let world_normal = ax * local_normal.x + ay * local_normal.y;
        return Some(CircleContact {
            normal: world_normal,
            depth: radius - distance,
        });
    }
    // Circle center is inside the box: push out through the nearest face.
    let dx = obb.half_extents.x - local.x.abs();
    let dy = obb.half_extents.y - local.y.abs();
    let (local_normal, face_distance) = if dx < dy {
        let sign = if local.x >= 0.0 { 1.0 } else { -1.0 };
        (Vec2::new(sign, 0.0), dx)
    } else {
        let sign = if local.y >= 0.0 { 1.0 } else { -1.0 };
        (Vec2::new(0.0, sign), dy)
    };
    let world_normal = ax * local_normal.x + ay * local_normal.y;
    Some(CircleContact {
        normal: world_normal,
        depth: radius + face_distance,
    })
}
