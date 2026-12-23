//! Continuous swept-circle collision tests.
//!
//! The sweep computes the earliest time of impact along a displacement
//! segment, preventing tunneling even for large per-tick displacements.

use crate::overlap::circle_obb_contact;
use crate::shapes::{Obb, Rect};
use glam::Vec2;

/// Result of a swept-circle test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepHit {
    /// Fraction of the displacement in `[0, 1]` at first impact.
    pub toi: f32,
    /// Contact point on the obstacle surface.
    pub point: Vec2,
    /// Unit normal pointing from the obstacle toward the circle.
    pub normal: Vec2,
}

const EPS: f32 = 1.0e-5;

/// Sweep a circle against an oriented box.
pub fn sweep_circle_vs_obb(
    center: Vec2,
    radius: f32,
    displacement: Vec2,
    obb: &Obb,
) -> Option<SweepHit> {
    let rel = obb.to_local(center);
    let (ax, ay) = obb.axes();
    let local_disp = Vec2::new(displacement.dot(ax), displacement.dot(ay));

    if let Some(contact) = circle_obb_contact(center, radius, obb) {
        if local_disp.dot(Vec2::new(contact.normal.dot(ax), contact.normal.dot(ay))) >= 0.0 {
            return None;
        }
        let point = if obb.contains_point(center) {
            let face_distance = (contact.depth - radius).max(0.0);
            center + contact.normal * face_distance
        } else {
            center - contact.normal * radius
        };
        return Some(SweepHit {
            toi: 0.0,
            point,
            normal: contact.normal,
        });
    }

    let hit = sweep_local_rect(rel, radius, local_disp, obb.half_extents)?;
    let world_normal = ax * hit.normal.x + ay * hit.normal.y;
    let world_point = obb.to_world(hit.point);
    Some(SweepHit {
        toi: hit.toi,
        point: world_point,
        normal: world_normal,
    })
}

/// Sweep a circle against an axis-aligned rectangle.
pub fn sweep_circle_vs_rect(
    center: Vec2,
    radius: f32,
    displacement: Vec2,
    rect: &Rect,
) -> Option<SweepHit> {
    sweep_circle_vs_obb(center, radius, displacement, &rect.to_obb())
}

/// Sweep a moving circle against a stationary circle.
pub fn sweep_circle_vs_circle(
    center: Vec2,
    radius: f32,
    displacement: Vec2,
    other_center: Vec2,
    other_radius: f32,
) -> Option<SweepHit> {
    let radius_sum = radius + other_radius;
    let start = center - other_center;
    let c = start.length_squared() - radius_sum * radius_sum;
    if c <= 0.0 {
        let normal = if start.length_squared() > 1.0e-12 {
            start.normalize()
        } else if displacement.length_squared() > 1.0e-12 {
            -displacement.normalize()
        } else {
            Vec2::X
        };
        if displacement.dot(normal) >= 0.0 {
            return None;
        }
        return Some(SweepHit {
            toi: 0.0,
            point: other_center + normal * other_radius,
            normal,
        });
    }
    let a = displacement.length_squared();
    if a < 1.0e-12 {
        return None;
    }
    let b = start.dot(displacement);
    if b >= 0.0 {
        return None;
    }
    let discriminant = b * b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let t = (-b - discriminant.sqrt()) / a;
    if !(0.0..=1.0).contains(&t) {
        return None;
    }
    let hit_center = center + displacement * t;
    let normal = (hit_center - other_center).normalize_or_zero();
    Some(SweepHit {
        toi: t,
        point: other_center + normal * other_radius,
        normal,
    })
}

struct LocalSweep {
    toi: f32,
    point: Vec2,
    normal: Vec2,
}

fn sweep_local_rect(rel: Vec2, radius: f32, disp: Vec2, half: Vec2) -> Option<LocalSweep> {
    let mut best: Option<LocalSweep> = None;
    let mut consider = |toi: f32, normal: Vec2| {
        consider_hit(&mut best, rel, radius, disp, toi, normal);
    };

    // Flat faces of the rounded rectangle.
    if disp.x < -EPS {
        let toi = (half.x + radius - rel.x) / disp.x;
        let y = rel.y + disp.y * toi;
        if y >= -half.y - EPS && y <= half.y + EPS {
            consider(toi, Vec2::X);
        }
    } else if disp.x > EPS {
        let toi = (-half.x - radius - rel.x) / disp.x;
        let y = rel.y + disp.y * toi;
        if y >= -half.y - EPS && y <= half.y + EPS {
            consider(toi, Vec2::NEG_X);
        }
    }
    if disp.y < -EPS {
        let toi = (half.y + radius - rel.y) / disp.y;
        let x = rel.x + disp.x * toi;
        if x >= -half.x - EPS && x <= half.x + EPS {
            consider(toi, Vec2::Y);
        }
    } else if disp.y > EPS {
        let toi = (-half.y - radius - rel.y) / disp.y;
        let x = rel.x + disp.x * toi;
        if x >= -half.x - EPS && x <= half.x + EPS {
            consider(toi, Vec2::NEG_Y);
        }
    }

    // Rounded corners: ray against four corner discs.
    let corners = [
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
    ];
    for corner in corners {
        if let Some(toi) = ray_circle_toi(rel, disp, corner, radius) {
            let hit_local = rel + disp * toi;
            let normal = (hit_local - corner).normalize_or_zero();
            consider(toi, normal);
        }
    }

    best
}

fn consider_hit(
    best: &mut Option<LocalSweep>,
    rel: Vec2,
    radius: f32,
    disp: Vec2,
    toi: f32,
    normal: Vec2,
) {
    if toi < -EPS || toi > 1.0 + EPS {
        return;
    }
    let toi = toi.clamp(0.0, 1.0);
    if disp.dot(normal) >= -1.0e-7 && toi <= EPS {
        return;
    }
    if best.as_ref().is_none_or(|b| toi < b.toi - EPS) {
        let hit_local = rel + disp * toi;
        let point_local = hit_local - normal * radius;
        *best = Some(LocalSweep {
            toi,
            point: point_local,
            normal,
        });
    }
}

fn ray_circle_toi(origin: Vec2, dir: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let m = origin - center;
    let a = dir.length_squared();
    if a < 1.0e-12 {
        return None;
    }
    let b = m.dot(dir);
    let c = m.length_squared() - radius * radius;
    let discriminant = b * b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let t = (-b - discriminant.sqrt()) / a;
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}
