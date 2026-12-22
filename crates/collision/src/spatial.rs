//! Deterministic spatial-hash broad phase partitioned by height layer.
//!
//! Multi-layer objects are inserted into every layer bucket they belong to,
//! while interaction is still validated by `LayerFilter::interacts`.

use crate::layer::{LayerFilter, LayerId};
use crate::shapes::Aabb;
use glam::Vec2;
use std::collections::HashMap;

#[derive(Clone, Debug)]
struct Entry {
    id: usize,
    filter: LayerFilter,
    aabb: Aabb,
}

/// Uniform-grid broad phase with independent buckets per height layer.
#[derive(Clone, Debug)]
pub struct SpatialHash {
    cell_size: f32,
    buckets: HashMap<(LayerId, i32, i32), Vec<usize>>,
    entries: Vec<Entry>,
}

impl SpatialHash {
    pub fn new(cell_size: f32) -> Self {
        assert!(cell_size > 0.0, "cell_size must be positive");
        Self {
            cell_size,
            buckets: HashMap::new(),
            entries: Vec::new(),
        }
    }

    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    pub fn clear(&mut self) {
        self.buckets.clear();
        self.entries.clear();
    }

    /// Insert an object into the buckets for every layer it belongs to.
    pub fn insert(&mut self, id: usize, filter: LayerFilter, aabb: Aabb) {
        let index = self.entries.len();
        self.entries.push(Entry { id, filter, aabb });
        let (min_x, min_y) = self.cell(Vec2::new(aabb.min.x, aabb.min.y));
        let (max_x, max_y) = self.cell(Vec2::new(aabb.max.x, aabb.max.y));
        let mut layers = filter.layers.bits();
        while layers != 0 {
            let layer_index = layers.trailing_zeros();
            layers &= layers - 1;
            let layer = LayerId(layer_index);
            for x in min_x..=max_x {
                for y in min_y..=max_y {
                    self.buckets.entry((layer, x, y)).or_default().push(index);
                }
            }
        }
    }

    /// Query objects on any of the filter's membership layers that can
    /// interact with it. Results are returned in deterministic ascending id
    /// order.
    pub fn query(&self, filter: LayerFilter, aabb: Aabb) -> Vec<usize> {
        let (min_x, min_y) = self.cell(Vec2::new(aabb.min.x, aabb.min.y));
        let (max_x, max_y) = self.cell(Vec2::new(aabb.max.x, aabb.max.y));
        let mut result = Vec::new();
        let mut layers = filter.layers.bits();
        while layers != 0 {
            let layer_index = layers.trailing_zeros();
            layers &= layers - 1;
            let layer = LayerId(layer_index);
            for x in min_x..=max_x {
                for y in min_y..=max_y {
                    let Some(bucket) = self.buckets.get(&(layer, x, y)) else {
                        continue;
                    };
                    for &entry_index in bucket {
                        let entry = &self.entries[entry_index];
                        if entry.filter.interacts(filter) && entry.aabb.overlaps(&aabb) {
                            result.push(entry.id);
                        }
                    }
                }
            }
        }
        result.sort_unstable();
        result.dedup();
        result
    }

    /// All candidate pairs that share a layer, pass layer masks and overlap
    /// in broad-phase AABBs. Returned sorted by `(id_a, id_b)`.
    pub fn potential_pairs(&self) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for bucket in self.buckets.values() {
            let mut indices = bucket.clone();
            indices.sort_unstable();
            indices.dedup();
            for i in 0..indices.len() {
                for j in (i + 1)..indices.len() {
                    let ea = &self.entries[indices[i]];
                    let eb = &self.entries[indices[j]];
                    if ea.id == eb.id {
                        continue;
                    }
                    if ea.filter.interacts(eb.filter) && ea.aabb.overlaps(&eb.aabb) {
                        let pair = if ea.id < eb.id {
                            (ea.id, eb.id)
                        } else {
                            (eb.id, ea.id)
                        };
                        pairs.push(pair);
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    fn cell(&self, point: Vec2) -> (i32, i32) {
        (
            (point.x / self.cell_size).floor() as i32,
            (point.y / self.cell_size).floor() as i32,
        )
    }
}
