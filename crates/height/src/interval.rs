//! Vertical intervals used by every collider and query.

/// Closed interval `[min_y, max_y]` of world heights in meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalInterval {
    pub min_y: f32,
    pub max_y: f32,
}

impl VerticalInterval {
    pub const fn new(min_y: f32, max_y: f32) -> Self {
        Self { min_y, max_y }
    }

    pub fn from_base_height(base_y: f32, height: f32) -> Self {
        Self {
            min_y: base_y,
            max_y: base_y + height,
        }
    }

    /// Strict interval overlap: `max(bottom) < min(top)`.
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.min_y.is_nan()
            || self.max_y.is_nan()
            || other.min_y.is_nan()
            || other.max_y.is_nan()
        {
            return false;
        }
        self.min_y.max(other.min_y) < self.max_y.min(other.max_y)
    }

    pub fn contains(&self, y: f32) -> bool {
        y >= self.min_y && y <= self.max_y
    }

    pub fn height(&self) -> f32 {
        (self.max_y - self.min_y).max(0.0)
    }

    pub fn translated(&self, delta_y: f32) -> Self {
        Self {
            min_y: self.min_y + delta_y,
            max_y: self.max_y + delta_y,
        }
    }
}
