//! Height field: layers, areas and support queries.

use crate::area::HeightArea;
use crate::surface::{SurfaceMaterial, SurfaceRole};
use collision::{LayerId, LayerMask};
use glam::Vec2;

/// A named height layer with a default ground height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightLayer {
    pub id: LayerId,
    pub base_height: f32,
    pub material: SurfaceMaterial,
}

impl HeightLayer {
    pub const fn new(id: LayerId, base_height: f32) -> Self {
        Self {
            id,
            base_height,
            material: SurfaceMaterial::new(1.0, 0.0),
        }
    }

    pub const fn with_material(mut self, material: SurfaceMaterial) -> Self {
        self.material = material;
        self
    }
}

/// Result of sampling the height field at a point on a layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightSample {
    pub layer: LayerId,
    pub height: f32,
    pub priority: i32,
    pub area_index: usize,
    pub material: SurfaceMaterial,
    pub role: SurfaceRole,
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
    pub material: SurfaceMaterial,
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

    fn sample_filtered(
        &self,
        layer: LayerId,
        position: Vec2,
        include_visual_only: bool,
    ) -> Option<HeightSample> {
        let mut best: Option<HeightSample> = None;
        for (index, area) in self.areas.iter().enumerate() {
            if area.layer != layer {
                continue;
            }
            if !include_visual_only && area.role == SurfaceRole::VisualOnly {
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
                    material: area.material,
                    role: area.role,
                });
            }
        }
        best
    }

    /// Sample the highest-priority collision area containing `position`.
    pub fn sample(&self, layer: LayerId, position: Vec2) -> Option<HeightSample> {
        self.sample_filtered(layer, position, false)
    }

    /// Sample the highest-priority area including visual-only elevations.
    pub fn sample_visual(&self, layer: LayerId, position: Vec2) -> Option<HeightSample> {
        self.sample_filtered(layer, position, true)
    }

    /// Collision surface height at a point, falling back to the layer base.
    pub fn height_at(&self, layer: LayerId, position: Vec2) -> f32 {
        self.sample(layer, position)
            .map_or_else(|| self.base_height(layer), |s| s.height)
    }

    /// Visual/model surface height at a point, including visual-only areas.
    pub fn visual_height_at(&self, layer: LayerId, position: Vec2) -> f32 {
        self.sample_visual(layer, position)
            .map_or_else(|| self.base_height(layer), |s| s.height)
    }

    pub fn surface_material(&self, layer: LayerId, position: Vec2) -> SurfaceMaterial {
        self.sample(layer, position)
            .map_or_else(|| self.layer_material(layer), |s| s.material)
    }

    pub fn layer_material(&self, layer: LayerId) -> SurfaceMaterial {
        self.layers
            .iter()
            .find(|l| l.id == layer)
            .map_or_else(SurfaceMaterial::default, |l| l.material)
    }

    pub fn area_at(&self, layer: LayerId, position: Vec2) -> Option<&HeightArea> {
        let sample = self.sample(layer, position)?;
        self.areas.get(sample.area_index)
    }

    /// Find the highest collision surface at or below `origin_y` on one layer
    /// within `max_distance` downward.
    fn support_on_layer(
        &self,
        layer: LayerId,
        position: Vec2,
        origin_y: f32,
        max_distance: f32,
    ) -> Option<Support> {
        let mut best: Option<Support> = None;
        for (index, area) in self.areas.iter().enumerate() {
            if area.layer != layer || !area.is_collision() {
                continue;
            }
            let Some(height) = area.height_at(position) else {
                continue;
            };
            let distance = origin_y - height;
            if distance < -1.0e-4 || distance > max_distance + 1.0e-4 {
                continue;
            }
            let candidate = Support {
                layer,
                height,
                distance,
                priority: area.priority,
                area_index: Some(index),
                material: area.material,
            };
            let better = match best {
                None => true,
                Some(current) => {
                    candidate.height > current.height + 1.0e-5
                        || ((candidate.height - current.height).abs() <= 1.0e-5
                            && candidate.priority > current.priority)
                }
            };
            if better {
                best = Some(candidate);
            }
        }
        if best.is_none() {
            let height = self.base_height(layer);
            let distance = origin_y - height;
            if !distance.is_nan()
                && distance >= -1.0e-4
                && distance <= max_distance + 1.0e-4
            {
                best = Some(Support {
                    layer,
                    height,
                    distance,
                    priority: 0,
                    area_index: None,
                    material: self.layer_material(layer),
                });
            }
        }
        best
    }

    /// Find the highest surface at or below `origin_y` on any layer in
    /// `layers`, within `max_distance` downward.
    ///
    /// The caller decides the search mask, origin and maximum drop. The library
    /// only reports collision-surface geometry.
    pub fn support_below(
        &self,
        layers: LayerMask,
        position: Vec2,
        origin_y: f32,
        max_distance: f32,
    ) -> Option<Support> {
        if origin_y.is_nan() || max_distance.is_nan() {
            return None;
        }
        let mut best: Option<Support> = None;
        let mut bits = layers.bits();
        while bits != 0 {
            let index = bits.trailing_zeros();
            bits &= bits - 1;
            let layer = LayerId(index);
            let Some(candidate) =
                self.support_on_layer(layer, position, origin_y, max_distance)
            else {
                continue;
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
