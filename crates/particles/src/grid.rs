//! Allocation-free uniform-grid broad phase for static particle prisms.

use std::collections::HashMap;

use collision::{Aabb, LayerFilter, Obb};
use glam::Vec2;

const DEFAULT_CELL_SIZE: f32 = 4.0;

#[derive(Clone, Debug)]
pub(crate) struct ParticleGrid {
    cell_size: f32,
    bounds: Option<Aabb>,
    buckets: HashMap<(u32, i32, i32), Vec<u32>>,
}

impl ParticleGrid {
    pub(crate) fn new(cell_size: f32) -> Self {
        let cell_size = if cell_size.is_finite() && cell_size > 0.0 {
            cell_size
        } else {
            DEFAULT_CELL_SIZE
        };
        Self {
            cell_size,
            bounds: None,
            buckets: HashMap::new(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.bounds = None;
        self.buckets.clear();
    }

    pub(crate) fn cell_size(&self) -> f32 {
        self.cell_size
    }

    pub(crate) fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    pub(crate) fn insert(&mut self, index: u32, filter: LayerFilter, footprint: &Obb) {
        let aabb = footprint.aabb();
        if !is_finite_aabb(&aabb) {
            return;
        }
        self.bounds = Some(match self.bounds {
            None => aabb,
            Some(current) => Aabb::new(current.min.min(aabb.min), current.max.max(aabb.max)),
        });
        let (min_x, min_z) = self.cell(aabb.min.x, aabb.min.y);
        let (max_x, max_z) = self.cell(aabb.max.x, aabb.max.y);
        let mut layers = filter.layers.bits();
        while layers != 0 {
            let layer = layers.trailing_zeros();
            layers &= layers - 1;
            for x in min_x..=max_x {
                for z in min_z..=max_z {
                    self.buckets.entry((layer, x, z)).or_default().push(index);
                }
            }
        }
    }

    /// Visit broad-phase candidates overlapping `aabb` on any query layer.
    /// Performs no heap allocation; duplicate prism indices are possible when
    /// one prism spans several query cells.
    pub(crate) fn for_each_candidate(
        &self,
        filter: LayerFilter,
        query: Aabb,
        mut visit: impl FnMut(u32),
    ) {
        if filter.layers.is_empty() || !is_finite_aabb(&query) {
            return;
        }
        let Some(bounds) = self.bounds else {
            return;
        };
        if !bounds.overlaps(&query) {
            return;
        }
        let clamped = Aabb::new(query.min.max(bounds.min), query.max.min(bounds.max));
        let (min_x, min_z) = self.cell(clamped.min.x, clamped.min.y);
        let (max_x, max_z) = self.cell(clamped.max.x, clamped.max.y);
        let mut layers = filter.layers.bits();
        while layers != 0 {
            let layer = layers.trailing_zeros();
            layers &= layers - 1;
            for x in min_x..=max_x {
                for z in min_z..=max_z {
                    if let Some(bucket) = self.buckets.get(&(layer, x, z)) {
                        for &index in bucket {
                            visit(index);
                        }
                    }
                }
            }
        }
    }

    fn cell(&self, x: f32, z: f32) -> (i32, i32) {
        (
            (x / self.cell_size).floor() as i32,
            (z / self.cell_size).floor() as i32,
        )
    }
}

fn is_finite_aabb(aabb: &Aabb) -> bool {
    aabb.min.is_finite() && aabb.max.is_finite()
}

/// Build an XZ AABB covering a swept circle along `from_xz -> to_xz`.
pub(crate) fn swept_circle_aabb(from: Vec2, to: Vec2, radius: f32) -> Aabb {
    let min = Vec2::new(from.x.min(to.x) - radius, from.y.min(to.y) - radius);
    let max = Vec2::new(from.x.max(to.x) + radius, from.y.max(to.y) + radius);
    Aabb::new(min, max)
}
