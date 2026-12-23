//! Geometry helpers for building flat, ramp and stair surfaces.
//!
//! These helpers do not contain gameplay rules such as layer transitions.

use crate::area::{AreaShape, HeightArea};
use crate::field::HeightField;
use collision::{LayerId, Obb};

/// Add a rectangular flat area.
pub fn add_flat(
    field: &mut HeightField,
    layer: LayerId,
    center: glam::Vec2,
    half_extents: glam::Vec2,
    height: f32,
    priority: i32,
) -> usize {
    let shape = AreaShape::Rect(collision::Rect::new(center, half_extents));
    field.add_area(HeightArea::flat(shape, layer, height, priority))
}

/// Add a ramp area between two XZ points.
#[allow(clippy::too_many_arguments)]
pub fn add_ramp(
    field: &mut HeightField,
    layer: LayerId,
    start: glam::Vec2,
    end: glam::Vec2,
    width: f32,
    start_height: f32,
    end_height: f32,
    priority: i32,
) -> usize {
    if !width.is_finite() || width <= 0.0 {
        panic!("add_ramp: width must be finite and positive");
    }
    let delta = end - start;
    let length = delta.length().max(1.0e-4);
    let rotation = delta.y.atan2(delta.x);
    let shape = AreaShape::Obb(Obb::new(
        (start + end) * 0.5,
        glam::Vec2::new(length * 0.5, width * 0.5),
        rotation,
    ));
    let area = HeightArea::ramp(shape, layer, start, end, start_height, end_height, priority);
    field.add_area(area)
}

/// Add a staircase made of flat steps. Returns area indices.
#[allow(clippy::too_many_arguments)]
pub fn add_stairs(
    field: &mut HeightField,
    layer: LayerId,
    start: glam::Vec2,
    end: glam::Vec2,
    width: f32,
    start_height: f32,
    end_height: f32,
    steps: u32,
    priority: i32,
) -> Vec<usize> {
    if let Err(error) = crate::validate_stairs(steps, width) {
        panic!("add_stairs: {error}");
    }
    let steps = steps.max(1);
    let delta = end - start;
    let length = delta.length().max(1.0e-4);
    let rotation = delta.y.atan2(delta.x);
    let segment_length = length / steps as f32;
    let mut indices = Vec::with_capacity(steps as usize);
    for i in 0..steps {
        let center = start + delta * ((i as f32 + 0.5) / steps as f32);
        let shape = AreaShape::Obb(Obb::new(
            center,
            glam::Vec2::new(segment_length * 0.5, width * 0.5),
            rotation,
        ));
        let height = start_height + (end_height - start_height) * ((i + 1) as f32 / steps as f32);
        indices.push(field.add_area(HeightArea::flat(shape, layer, height, priority)));
    }
    indices
}
