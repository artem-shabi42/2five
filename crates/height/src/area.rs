//! Height areas: flat surfaces and ramps with priority.

use crate::surface::{SurfaceMaterial, SurfaceRole};
use collision::{LayerId, Obb, Rect};
use glam::Vec2;

/// Footprint of a height area in the XZ plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AreaShape {
    Rect(Rect),
    Obb(Obb),
}

impl AreaShape {
    pub fn contains(&self, point: Vec2) -> bool {
        match self {
            Self::Rect(rect) => rect.contains_point(point),
            Self::Obb(obb) => obb.contains_point(point),
        }
    }
}

/// Surface profile of a height area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeightKind {
    /// Constant height surface.
    Flat { height: f32 },
    /// Linear ramp from `start` to `end` in XZ.
    Ramp {
        start: Vec2,
        end: Vec2,
        start_height: f32,
        end_height: f32,
    },
}

impl HeightKind {
    pub fn height_at(&self, position: Vec2) -> f32 {
        match *self {
            Self::Flat { height } => height,
            Self::Ramp {
                start,
                end,
                start_height,
                end_height,
            } => {
                let axis = end - start;
                let length_sq = axis.length_squared();
                if length_sq < 1.0e-8 {
                    return start_height;
                }
                let t = ((position - start).dot(axis) / length_sq).clamp(0.0, 1.0);
                start_height + (end_height - start_height) * t
            }
        }
    }

    pub fn min_height(&self) -> f32 {
        match *self {
            Self::Flat { height } => height,
            Self::Ramp {
                start_height,
                end_height,
                ..
            } => start_height.min(end_height),
        }
    }

    pub fn max_height(&self) -> f32 {
        match *self {
            Self::Flat { height } => height,
            Self::Ramp {
                start_height,
                end_height,
                ..
            } => start_height.max(end_height),
        }
    }
}

/// A height surface with a footprint, layer and priority.
///
/// The height crate only describes geometry. Rules such as "climb", "fall" or
/// "switch layer" belong to the game using these queries.
#[derive(Clone, Debug, PartialEq)]
pub struct HeightArea {
    pub shape: AreaShape,
    pub layer: LayerId,
    pub kind: HeightKind,
    pub priority: i32,
    pub material: SurfaceMaterial,
    pub role: SurfaceRole,
}

impl HeightArea {
    pub fn flat(shape: AreaShape, layer: LayerId, height: f32, priority: i32) -> Self {
        Self {
            shape,
            layer,
            kind: HeightKind::Flat { height },
            priority,
            material: SurfaceMaterial::default(),
            role: SurfaceRole::Collision,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ramp(
        shape: AreaShape,
        layer: LayerId,
        start: Vec2,
        end: Vec2,
        start_height: f32,
        end_height: f32,
        priority: i32,
    ) -> Self {
        Self {
            shape,
            layer,
            kind: HeightKind::Ramp {
                start,
                end,
                start_height,
                end_height,
            },
            priority,
            material: SurfaceMaterial::default(),
            role: SurfaceRole::Collision,
        }
    }

    pub fn with_material(mut self, material: SurfaceMaterial) -> Self {
        self.material = material;
        self
    }

    pub fn with_role(mut self, role: SurfaceRole) -> Self {
        self.role = role;
        self
    }

    /// Make this area affect only the model/visual height.
    pub fn visual_only(mut self) -> Self {
        self.role = SurfaceRole::VisualOnly;
        self
    }

    pub fn is_collision(&self) -> bool {
        self.role == SurfaceRole::Collision
    }

    pub fn contains(&self, point: Vec2) -> bool {
        self.shape.contains(point)
    }

    pub fn height_at(&self, point: Vec2) -> Option<f32> {
        if self.contains(point) {
            Some(self.kind.height_at(point))
        } else {
            None
        }
    }

    pub fn top_height(&self) -> f32 {
        self.kind.max_height()
    }
}
