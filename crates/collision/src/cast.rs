//! Line/ray casts against circles, rectangles and oriented boxes.

use crate::shapes::{Obb, Rect};
use glam::Vec2;

/// A ray in the XZ plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec2,
    /// Normalized direction.
    pub dir: Vec2,
    pub max_distance: f32,
}

impl Ray {
    pub fn new(origin: Vec2, dir: Vec2, max_distance: f32) -> Self {
        let dir = dir.normalize_or_zero();
        Self {
            origin,
            dir,
            max_distance: max_distance.max(0.0),
        }
    }

    pub fn at(&self, distance: f32) -> Vec2 {
        self.origin + self.dir * distance
    }
}

/// Hit result of a ray cast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub distance: f32,
    pub point: Vec2,
    pub normal: Vec2,
}

/// Cast a ray against a circle.
pub fn ray_vs_circle(ray: &Ray, center: Vec2, radius: f32) -> Option<RayHit> {
    let m = ray.origin - center;
    let c = m.length_squared() - radius * radius;
    if c <= 0.0 {
        let normal = if m.length_squared() > 1.0e-12 {
            m.normalize()
        } else {
            -ray.dir
        };
        return Some(RayHit {
            distance: 0.0,
            point: ray.origin,
            normal,
        });
    }
    let b = m.dot(ray.dir);
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let sqrt_d = discriminant.sqrt();
    let t = -b - sqrt_d;
    if t < 0.0 || t > ray.max_distance {
        return None;
    }
    let point = ray.at(t);
    Some(RayHit {
        distance: t,
        point,
        normal: (point - center).normalize_or_zero(),
    })
}

/// Cast a ray against an oriented box.
pub fn ray_vs_obb(ray: &Ray, obb: &Obb) -> Option<RayHit> {
    let (ax, ay) = obb.axes();
    let local_origin = obb.to_local(ray.origin);
    let local_dir = Vec2::new(ray.dir.dot(ax), ray.dir.dot(ay));
    let hit = ray_vs_local_rect(local_origin, local_dir, obb.half_extents, ray.max_distance)?;
    let world_point = obb.to_world(hit.point);
    let world_normal = ax * hit.normal.x + ay * hit.normal.y;
    Some(RayHit {
        distance: hit.distance,
        point: world_point,
        normal: world_normal,
    })
}

/// Cast a ray against an axis-aligned rectangle.
pub fn ray_vs_rect(ray: &Ray, rect: &Rect) -> Option<RayHit> {
    let local_origin = ray.origin - rect.center;
    let hit = ray_vs_local_rect(local_origin, ray.dir, rect.half_extents, ray.max_distance)?;
    Some(RayHit {
        distance: hit.distance,
        point: hit.point + rect.center,
        normal: hit.normal,
    })
}

struct LocalHit {
    distance: f32,
    point: Vec2,
    normal: Vec2,
}

fn ray_vs_local_rect(
    origin: Vec2,
    dir: Vec2,
    half_extents: Vec2,
    max_distance: f32,
) -> Option<LocalHit> {
    let mut t_min = 0.0_f32;
    let mut t_max = max_distance;
    let mut normal = Vec2::ZERO;
    let mut hit_axis = false;

    for axis in 0..2 {
        let o = origin[axis];
        let d = dir[axis];
        let h = half_extents[axis];
        if d.abs() < 1.0e-8 {
            if o < -h || o > h {
                return None;
            }
            continue;
        }
        let mut t1 = (-h - o) / d;
        let mut t2 = (h - o) / d;
        let mut n1 = Vec2::ZERO;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        n1[axis] = if d > 0.0 { -1.0 } else { 1.0 };
        if t1 > t_min {
            t_min = t1;
            normal = n1;
            hit_axis = true;
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return None;
        }
    }

    if !hit_axis && t_min == 0.0 {
        // Origin was already inside the box.
        let dx = half_extents.x - origin.x.abs();
        let dy = half_extents.y - origin.y.abs();
        if dx < dy {
            normal = Vec2::new(if origin.x >= 0.0 { 1.0 } else { -1.0 }, 0.0);
        } else {
            normal = Vec2::new(0.0, if origin.y >= 0.0 { 1.0 } else { -1.0 });
        }
    }

    if t_min < 0.0 || t_min > max_distance {
        return None;
    }
    Some(LocalHit {
        distance: t_min,
        point: origin + dir * t_min,
        normal,
    })
}
