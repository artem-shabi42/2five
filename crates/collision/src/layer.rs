//! Height layers and collision filtering.
//!
//! Different height layers never interact. A [`LayerFilter`] carries both the
//! layer an object belongs to and a bitmask of layers it may interact with.
//! Interaction is only possible when both objects belong to the same explicit
//! layer and each mask contains the other layer.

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
}

/// Layer membership plus the mask of layers this object may interact with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayerFilter {
    /// Active height layer of the object.
    pub layer: LayerId,
    /// Layers the object is allowed to interact with.
    pub mask: LayerMask,
}

impl LayerFilter {
    /// Construct a filter from a layer and an explicit mask.
    pub const fn new(layer: LayerId, mask: LayerMask) -> Self {
        Self { layer, mask }
    }

    /// Filter that interacts only with other objects on the same layer.
    pub const fn same_layer(layer: LayerId) -> Self {
        Self {
            layer,
            mask: layer.bit(),
        }
    }

    /// Whether the mask alone allows the given layer.
    pub const fn allows_layer(self, layer: LayerId) -> bool {
        self.mask.contains(layer)
    }

    /// Whether two objects are allowed to interact.
    ///
    /// Cross-layer interactions are always rejected, even if a mask includes
    /// multiple bits.
    pub const fn interacts(self, other: Self) -> bool {
        self.layer.0 == other.layer.0
            && self.mask.contains(other.layer)
            && other.mask.contains(self.layer)
    }
}
