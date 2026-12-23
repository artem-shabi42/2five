//! Error types for height operations.

use thiserror::Error;

/// Errors that can occur when validating height configuration.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum HeightError {
    #[error("step count must be at least one")]
    ZeroSteps,
    #[error("width must be positive")]
    InvalidWidth,
}

/// Validate parameters used by staircase helpers.
pub fn validate_stairs(steps: u32, width: f32) -> Result<(), HeightError> {
    if steps == 0 {
        return Err(HeightError::ZeroSteps);
    }
    if !width.is_finite() || width <= 0.0 {
        return Err(HeightError::InvalidWidth);
    }
    Ok(())
}
