mod area;
mod error;
mod field;
mod helpers;
mod interval;
mod math;

pub use area::{AreaShape, HeightArea, HeightKind};
pub use error::{validate_stairs, HeightError};
pub use field::{HeightField, HeightLayer, HeightSample, Support};
pub use helpers::{add_flat, add_ramp, add_stairs};
pub use interval::VerticalInterval;
pub use math::{gravity_integrate, smoothing_step};
