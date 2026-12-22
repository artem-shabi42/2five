//! Height layers and collision filtering.
//!
//! Every collider/query carries an explicit [`LayerFilter`] with:
//! - membership (`layers`) — the set of height layers it exists on;
//! - interaction mask (`mask`) — the layers it is allowed to hit / be hit by.
//!
//! Two filters interact only on a shared membership layer that both masks
//! allow. Single-layer objects on different layers never interact, while a
//! multi-layer collider or query (for example an upward sword swipe) can hit
//! several layers at once. `layer` is kept as the primary/first layer for
//! callers that still need a single representative layer.

/// Identifier of an explicit height layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayerId(pub u32);

impl LayerId {
    /// Create a layer id from a zero-based layer index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// The single-bit mask representing this layer.
    pub const fn bit(self) -> LayerMask {
        LayerMask::from_bit(self.0)
    }
}

/// Bitmask of height layers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LayerMask(pub u32);

impl LayerMask {
    /// No layers selected.
    pub const EMPTY: Self = Self(0);
    /// All 32 available layers selected.
    pub const ALL: Self = Self(u32::MAX);

    /// Create a mask from raw bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Raw mask bits.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Mask containing a single layer bit.
    pub const fn from_bit(index: u32) -> Self {
        if index < 32 {
            Self(1u32 << index)
        } else {
            Self(0)
        }
    }

    /// Mask containing only the given layer.
    pub const fn from_layer(layer: LayerId) -> Self {
        layer.bit()
    }

    /// Whether this mask contains the given layer.
    pub const fn contains(self, layer: LayerId) -> bool {
        layer.0 < 32 && (self.0 & (1u32 << layer.0)) != 0
    }

    /// Whether two masks share at least one layer.
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    /// Union of two masks.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Intersection of two masks.
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Whether no layer bit is set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// First (lowest-index) layer in the mask, or `LayerId(0)` when empty.
    pub const fn first_layer(self) -> LayerId {
        if self.0 == 0 {
            LayerId(0)
        } else {
            LayerId(self.0.trailing_zeros())
        }
    }

    /// Remove a layer from the mask.
    pub const fn without(self, layer: LayerId) -> Self {
        if layer.0 < 32 {
            Self(self.0 & !(1u32 << layer.0))
        } else {
            self
        }
    }
}

/// Layer membership plus the mask of layers this object may interact with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayerFilter {
    /// Primary/first layer for single-layer callers and display.
    pub layer: LayerId,
    /// Set of layers this collider/query exists on.
    pub layers: LayerMask,
    /// Layers this object is allowed to interact with.
    pub mask: LayerMask,
}

impl LayerFilter {
    /// Single-layer filter with an explicit interaction mask.
    pub const fn new(layer: LayerId, mask: LayerMask) -> Self {
        Self {
            layer,
            layers: layer.bit(),
            mask,
        }
    }

    /// Multi-layer membership with an explicit interaction mask.
    pub const fn from_layers(layers: LayerMask, mask: LayerMask) -> Self {
        Self {
            layer: layers.first_layer(),
            layers,
            mask,
        }
    }

    /// Multi-layer filter that both belongs to and interacts with `layers`.
    pub const fn multi(layers: LayerMask) -> Self {
        Self::from_layers(layers, layers)
    }

    /// Filter that interacts only with objects sharing the same single layer.
    pub const fn same_layer(layer: LayerId) -> Self {
        Self {
            layer,
            layers: layer.bit(),
            mask: layer.bit(),
        }
    }

    /// Replace membership layers, updating the primary layer as well.
    pub const fn with_layers(mut self, layers: LayerMask) -> Self {
        self.layers = layers;
        self.layer = layers.first_layer();
        self
    }

    /// Replace the interaction mask.
    pub const fn with_mask(mut self, mask: LayerMask) -> Self {
        self.mask = mask;
        self
    }

    /// Whether the mask alone allows the given layer.
    pub const fn allows_layer(self, layer: LayerId) -> bool {
        self.mask.contains(layer)
    }

    /// Whether this filter belongs to the given layer.
    pub const fn contains_layer(self, layer: LayerId) -> bool {
        self.layers.contains(layer)
    }

    /// Whether two filters may interact.
    ///
    /// There must be at least one common membership bit that is also allowed
    /// by both interaction masks.
    pub const fn interacts(self, other: Self) -> bool {
        let common = self.layers.0 & other.layers.0;
        common != 0 && (common & self.mask.0) != 0 && (common & other.mask.0) != 0
    }
}
