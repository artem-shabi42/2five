//! Height helpers: ramps, stairs and teleport transitions.

use crate::area::{AreaShape, HeightArea};
use crate::field::HeightField;
use collision::{LayerId, Obb};
use glam::Vec2;

/// Add a flat area on `from` that transitions to `to` when stood on.
pub fn add_flat_transition(
    field: &mut HeightField,
    from: LayerId,
    to: LayerId,
    shape: AreaShape,
    height: f32,
    priority: i32,
) -> usize {
    let area = HeightArea::flat(shape, from, height, priority).with_transition(to);
    field.add_area(area)
}

/// Add a ramp area on `from` that transitions to `to` when its top is reached.
#[allow(clippy::too_many_arguments)]
pub fn add_ramp_transition(
    field: &mut HeightField,
    from: LayerId,
    to: LayerId,
    start: Vec2,
    end: Vec2,
    width: f32,
    start_height: f32,
    end_height: f32,
    priority: i32,
) -> usize {
    let delta = end - start;
    let length = delta.length().max(1.0e-4);
    let rotation = delta.y.atan2(delta.x);
    let shape = AreaShape::Obb(Obb::new(
        (start + end) * 0.5,
        Vec2::new(length * 0.5, width * 0.5),
        rotation,
    ));
    let area = HeightArea::ramp(shape, from, start, end, start_height, end_height, priority)
        .with_transition(to);
    field.add_area(area)
}

/// Add a staircase made of flat steps on `from` whose last step transitions
/// to `to`. Returns the indices of the spawned step areas.
#[allow(clippy::too_many_arguments)]
pub fn add_stairs_transition(
    field: &mut HeightField,
    from: LayerId,
    to: LayerId,
    start: Vec2,
    end: Vec2,
    width: f32,
    start_height: f32,
    end_height: f32,
    steps: u32,
    priority: i32,
) -> Vec<usize> {
    let steps = steps.max(1);
    debug_assert!(crate::validate_stairs(steps, width).is_ok());
    let delta = end - start;
    let length = delta.length().max(1.0e-4);
    let rotation = delta.y.atan2(delta.x);
    let segment_length = length / steps as f32;
    let mut indices = Vec::with_capacity(steps as usize);
    for i in 0..steps {
        let center = start + delta * ((i as f32 + 0.5) / steps as f32);
        let shape = AreaShape::Obb(Obb::new(
            center,
            Vec2::new(segment_length * 0.5, width * 0.5),
            rotation,
        ));
        let height = start_height + (end_height - start_height) * ((i + 1) as f32 / steps as f32);
        let mut area = HeightArea::flat(shape, from, height, priority);
        if i + 1 == steps {
            area = area.with_transition(to);
        }
        indices.push(field.add_area(area));
    }
    indices
}
