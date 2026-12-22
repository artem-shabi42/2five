//! Axis-aligned rectangles, oriented boxes and axis-aligned bounds.

use glam::Vec2;

/// Axis-aligned bounding box in XZ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self {
            min: min.min(max),
            max: min.max(max),
        }
    }

    pub fn from_center_half_extents(center: Vec2, half_extents: Vec2) -> Self {
        let h = half_extents.abs();
        Self {
            min: center - h,
            max: center + h,
        }
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    pub fn expanded(&self, amount: f32) -> Self {
        let e = Vec2::splat(amount);
        Self {
            min: self.min - e,
            max: self.max + e,
        }
    }
}

/// Axis-aligned rectangle in XZ defined by center and half extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub center: Vec2,
    pub half_extents: Vec2,
}

impl Rect {
    pub const fn new(center: Vec2, half_extents: Vec2) -> Self {
        Self {
            center,
            half_extents,
        }
    }

    pub fn from_min_max(min: Vec2, max: Vec2) -> Self {
        let center = (min + max) * 0.5;
        let half_extents = (max - min).abs() * 0.5;
        Self {
            center,
            half_extents,
        }
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        let local = (point - self.center).abs();
        local.x <= self.half_extents.x && local.y <= self.half_extents.y
    }

    pub fn closest_point(&self, point: Vec2) -> Vec2 {
        let local = (point - self.center).clamp(-self.half_extents, self.half_extents);
        self.center + local
    }

    pub fn to_obb(&self) -> Obb {
        Obb::new(self.center, self.half_extents, 0.0)
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::from_center_half_extents(self.center, self.half_extents)
    }
}

/// Oriented box (OBB) in XZ, rotated by `rotation` radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obb {
    pub center: Vec2,
    /// Half extents along the local X and local Y (world Z) axes.
    pub half_extents: Vec2,
    pub rotation: f32,
}

impl Obb {
    pub const fn new(center: Vec2, half_extents: Vec2, rotation: f32) -> Self {
        Self {
            center,
            half_extents,
            rotation,
        }
    }

    pub fn from_rect(rect: Rect) -> Self {
        Self::new(rect.center, rect.half_extents, 0.0)
    }

    /// Local X and Y axes expressed in world coordinates.
    pub fn axes(&self) -> (Vec2, Vec2) {
        let (sin, cos) = self.rotation.sin_cos();
        (Vec2::new(cos, sin), Vec2::new(-sin, cos))
    }

    pub fn to_world(&self, local: Vec2) -> Vec2 {
        let (ax, ay) = self.axes();
        self.center + ax * local.x + ay * local.y
    }

    pub fn to_local(&self, world: Vec2) -> Vec2 {
        let (ax, ay) = self.axes();
        let delta = world - self.center;
        Vec2::new(delta.dot(ax), delta.dot(ay))
    }

    pub fn local_closest_point(&self, local: Vec2) -> Vec2 {
        local.clamp(-self.half_extents, self.half_extents)
    }

    pub fn closest_point(&self, world: Vec2) -> Vec2 {
        self.to_world(self.local_closest_point(self.to_local(world)))
    }

    pub fn contains_point(&self, world: Vec2) -> bool {
        let local = self.to_local(world).abs();
        local.x <= self.half_extents.x && local.y <= self.half_extents.y
    }

    pub fn aabb(&self) -> Aabb {
        let (ax, ay) = self.axes();
        let extent = ax.abs() * self.half_extents.x + ay.abs() * self.half_extents.y;
        Aabb::from_center_half_extents(self.center, extent)
    }

    /// Separating-axis overlap test against another OBB.
    pub fn overlaps(&self, other: &Self) -> bool {
        let (a0, a1) = self.axes();
        let (b0, b1) = other.axes();
        let axes = [a0, a1, b0, b1];
        let delta = other.center - self.center;
        for axis in axes {
            let dist = delta.dot(axis).abs();
            let ra =
                self.half_extents.x * a0.dot(axis).abs() + self.half_extents.y * a1.dot(axis).abs();
            let rb = other.half_extents.x * b0.dot(axis).abs()
                + other.half_extents.y * b1.dot(axis).abs();
            if dist > ra + rb {
                return false;
            }
        }
        true
    }
}
