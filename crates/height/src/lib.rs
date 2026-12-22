mod area;
mod error;
mod field;
mod interval;
mod transition;
mod vertical;

pub use area::{AreaShape, HeightArea, HeightKind};
pub use error::{validate_stairs, HeightError};
pub use field::{HeightField, HeightLayer, HeightSample};
pub use interval::VerticalInterval;
pub use transition::{add_flat_transition, add_ramp_transition, add_stairs_transition};
pub use vertical::{
    smooth_height, step_vertical, teleport, teleport_state, HeightConfig, HeightState, VerticalStep,
};
