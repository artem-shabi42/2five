mod area;
mod bands;
mod error;
mod field;
mod helpers;
mod interval;
mod math;
mod surface;

pub use area::{AreaShape, HeightArea, HeightKind};
pub use bands::{LayerBands, MAX_LAYERS};
pub use error::{validate_stairs, HeightError};
pub use field::{HeightField, HeightLayer, HeightSample, Support};
pub use helpers::{add_flat, add_ramp, add_stairs};
pub use interval::VerticalInterval;
pub use math::{gravity_integrate, smoothing_step};
pub use surface::{SurfaceMaterial, SurfaceRole};
