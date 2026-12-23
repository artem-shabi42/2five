//! Uniform vertical layer bands derived from a configured layer height.

use crate::interval::VerticalInterval;
use collision::{LayerId, LayerMask};

/// Up to 32 layers fit into a [`LayerMask`].
pub const MAX_LAYERS: u32 = 32;

/// Uniform vertical layout of height layers.
///
/// Layer `n` occupies `[n * layer_height, (n + 1) * layer_height)`. The
/// topmost configured layer extends upward without a limit. The layout is
/// configured once with the physics world and is pure geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerBands {
    pub layer_height: f32,
    pub layer_count: u32,
}

impl Default for LayerBands {
    fn default() -> Self {
        Self::new(1.0, MAX_LAYERS)
    }
}

impl LayerBands {
    /// Create a band layout. Invalid/non-positive heights fall back to `1.0`,
    /// and the layer count is clamped to `1..=MAX_LAYERS`.
    pub fn new(layer_height: f32, layer_count: u32) -> Self {
        let layer_height = if layer_height.is_finite() && layer_height > 0.0 {
            layer_height
        } else {
            1.0
        };
        Self {
            layer_height,
            layer_count: layer_count.clamp(1, MAX_LAYERS),
        }
    }

    /// Vertical interval `[min_y, max_y]` of a layer band.
    pub fn band(&self, layer: LayerId) -> (f32, f32) {
        let (layer_height, layer_count) = self.sanitized();
        let min = layer.0 as f32 * layer_height;
        let max = if layer.0 + 1 >= layer_count {
            f32::INFINITY
        } else {
            (layer.0 + 1) as f32 * layer_height
        };
        (min, max)
    }

    /// Layer containing a single height, clamped to the configured range.
    pub fn layer_at_height(&self, y: f32) -> LayerId {
        let (layer_height, layer_count) = self.sanitized();
        if !y.is_finite() || y <= 0.0 {
            return LayerId(0);
        }
        let index = (y / layer_height).floor();
        let index = if index >= layer_count as f32 {
            layer_count - 1
        } else {
            index as u32
        };
        LayerId(index)
    }

    /// Layers whose vertical bands strictly overlap `interval`.
    pub fn layers_for_interval(&self, interval: &VerticalInterval) -> LayerMask {
        if interval.min_y.is_nan() || interval.max_y.is_nan() {
            return LayerMask::EMPTY;
        }
        let (_, layer_count) = self.sanitized();
        let mut bits = 0u32;
        for index in 0..layer_count {
            let (min, max) = self.band(LayerId(index));
            if interval.min_y.max(min) < interval.max_y.min(max) {
                bits |= 1u32 << index;
            }
        }
        if bits == 0 {
            let layer = self.layer_at_height(interval.min_y.max(interval.max_y));
            bits = layer.bit().bits();
        }
        LayerMask::from_bits(bits)
    }

    fn sanitized(&self) -> (f32, u32) {
        let layer_height = if self.layer_height.is_finite() && self.layer_height > 0.0 {
            self.layer_height
        } else {
            1.0
        };
        (layer_height, self.layer_count.clamp(1, MAX_LAYERS))
    }
}
