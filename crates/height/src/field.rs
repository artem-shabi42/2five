//! Height field: layers, areas and priority-based surface sampling.

use crate::area::{HeightArea, HeightKind};
use collision::LayerId;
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
    pub top_height: f32,
    pub kind: HeightKind,
    pub transition_to: Option<LayerId>,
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
    ///
    /// Ties preserve insertion order so sampling is deterministic.
    pub fn sample(&self, layer: LayerId, position: Vec2) -> Option<HeightSample> {
        let mut best: Option<HeightSample> = None;
        for (index, area) in self.areas.iter().enumerate() {
            if area.layer != layer {
                continue;
            }
            let Some(height) = area.height_at(position) else {
                continue;
            };
            let better = best.is_none_or(|b| area.priority > b.priority);
            if better {
                best = Some(HeightSample {
                    layer,
                    height,
                    priority: area.priority,
                    area_index: index,
                    top_height: area.top_height(),
                    kind: area.kind,
                    transition_to: area.transition_to,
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
}
