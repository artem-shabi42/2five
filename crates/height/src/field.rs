//! Height field: layers, areas and support queries.

use crate::area::HeightArea;
use collision::{LayerId, LayerMask};
use glam::Vec2;

/// A named height layer with a default ground height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightLayer {
    pub id: LayerId,
    pub base_height: f32,
}

impl HeightLayer {
    pub const fn new(id: LayerId, base_height: f32) -> Self {
        Self { id, base_height }
    }
}

/// Result of sampling the height field at a point on a layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightSample {
    pub layer: LayerId,
    pub height: f32,
    pub priority: i32,
    pub area_index: usize,
}

/// A surface found under a point by a support query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Support {
    pub layer: LayerId,
    pub height: f32,
    /// Vertical distance from the query origin down to the surface.
    pub distance: f32,
    pub priority: i32,
    /// `None` when the support is the layer's base height.
    pub area_index: Option<usize>,
}

/// Collection of height layers and areas.
#[derive(Clone, Debug, Default)]
pub struct HeightField {
    layers: Vec<HeightLayer>,
    areas: Vec<HeightArea>,
}

impl HeightField {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_layer(&mut self, layer: HeightLayer) -> &mut Self {
        if let Some(existing) = self.layers.iter_mut().find(|l| l.id == layer.id) {
            *existing = layer;
        } else {
            self.layers.push(layer);
        }
        self
    }

    pub fn add_area(&mut self, area: HeightArea) -> usize {
        let index = self.areas.len();
        self.areas.push(area);
        index
    }

    pub fn layers(&self) -> &[HeightLayer] {
        &self.layers
    }

    pub fn areas(&self) -> &[HeightArea] {
        &self.areas
    }

    pub fn base_height(&self, layer: LayerId) -> f32 {
        self.layers
            .iter()
            .find(|l| l.id == layer)
            .map_or(0.0, |l| l.base_height)
    }

    /// Sample the highest-priority area containing `position` on `layer`.
    pub fn sample(&self, layer: LayerId, position: Vec2) -> Option<HeightSample> {
        let mut best: Option<HeightSample> = None;
        for (index, area) in self.areas.iter().enumerate() {
            if area.layer != layer {
                continue;
            }
            let Some(height) = area.height_at(position) else {
                continue;
            };
            if best.is_none_or(|b| area.priority > b.priority) {
                best = Some(HeightSample {
                    layer,
                    height,
                    priority: area.priority,
                    area_index: index,
                });
            }
        }
        best
    }

    /// Surface height at a point, falling back to the layer base height.
    pub fn height_at(&self, layer: LayerId, position: Vec2) -> f32 {
        self.sample(layer, position)
            .map_or_else(|| self.base_height(layer), |s| s.height)
    }

    pub fn area_at(&self, layer: LayerId, position: Vec2) -> Option<&HeightArea> {
        let sample = self.sample(layer, position)?;
        self.areas.get(sample.area_index)
    }

    /// Find the highest surface at or below `origin_y` on any layer in
    /// `layers`, within `max_distance` downward.
    ///
    /// The game decides the search mask, origin and maximum drop. The library
    /// only reports geometry.
    pub fn support_below(
        &self,
        layers: LayerMask,
        position: Vec2,
        origin_y: f32,
        max_distance: f32,
    ) -> Option<Support> {
        let mut best: Option<Support> = None;
        let mut bits = layers.bits();
        while bits != 0 {
            let index = bits.trailing_zeros();
            bits &= bits - 1;
            let layer = LayerId(index);
            let sample = self.sample(layer, position);
            let height = sample
                .map(|s| s.height)
                .unwrap_or_else(|| self.base_height(layer));
            let distance = origin_y - height;
            if distance < -1.0e-4 || distance > max_distance + 1.0e-4 {
                continue;
            }
            let candidate = Support {
                layer,
                height,
                distance,
                priority: sample.map_or(0, |s| s.priority),
                area_index: sample.map(|s| s.area_index),
            };
            let better = match best {
                None => true,
                Some(current) => {
                    candidate.height > current.height + 1.0e-5
                        || ((candidate.height - current.height).abs() <= 1.0e-5
                            && candidate.layer < current.layer)
                }
            };
            if better {
                best = Some(candidate);
            }
        }
        best
    }
}
