//! Static particle environment: prisms with vertical intervals and layer filters.

use collision::{LayerFilter, Obb};
use height::VerticalInterval;
use logging::debug;

use crate::grid::{swept_circle_aabb, ParticleGrid};
use crate::types::ParticlePrismId;

/// Static solid collider for particles: XZ OBB + vertical interval + layer filter.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticlePrism {
    pub id: ParticlePrismId,
    pub footprint: Obb,
    pub interval: VerticalInterval,
    pub filter: LayerFilter,
}

/// Static particle collision space with a deterministic uniform-grid broad phase.
#[derive(Clone, Debug)]
pub struct ParticleSpace {
    prisms: Vec<ParticlePrism>,
    grid: ParticleGrid,
}

impl ParticleSpace {
    pub fn new() -> Self {
        Self::with_cell_size(4.0)
    }

    pub fn with_cell_size(cell_size: f32) -> Self {
        Self {
            prisms: Vec::new(),
            grid: ParticleGrid::new(cell_size),
        }
    }

    pub fn from_prisms(prisms: impl IntoIterator<Item = ParticlePrism>) -> Self {
        let mut space = Self::new();
        for prism in prisms {
            space.add_prism(prism.id, prism.footprint, prism.interval, prism.filter);
        }
        space
    }

    /// Add one static prism. Prisms are static; rebuilding is only needed after `clear`.
    pub fn add_prism(
        &mut self,
        id: ParticlePrismId,
        footprint: Obb,
        interval: VerticalInterval,
        filter: LayerFilter,
    ) {
        let index = self.prisms.len() as u32;
        self.grid.insert(index, filter, &footprint);
        self.prisms.push(ParticlePrism {
            id,
            footprint,
            interval,
            filter,
        });
    }

    pub fn clear(&mut self) {
        self.prisms.clear();
        self.grid.clear();
        debug!(
            "particles: cleared space (cell_size={:.2})",
            self.grid.cell_size()
        );
    }

    pub fn prism_count(&self) -> usize {
        self.prisms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.prisms.is_empty()
    }

    pub fn prisms(&self) -> &[ParticlePrism] {
        &self.prisms
    }

    pub fn cell_size(&self) -> f32 {
        self.grid.cell_size()
    }

    pub fn grid_bucket_count(&self) -> usize {
        self.grid.bucket_count()
    }

    /// Broad-phase candidate count for a swept circle query (diagnostics/tests).
    pub fn candidate_count(
        &self,
        from: glam::Vec3,
        to: glam::Vec3,
        radius: f32,
        filter: LayerFilter,
    ) -> usize {
        if !is_valid_query(from, to, radius) {
            return 0;
        }
        let aabb = swept_circle_aabb(
            glam::Vec2::new(from.x, from.z),
            glam::Vec2::new(to.x, to.z),
            radius,
        );
        let mut count = 0usize;
        self.grid.for_each_candidate(filter, aabb, |_| count += 1);
        count
    }

    pub(crate) fn grid_candidates(
        &self,
        filter: LayerFilter,
        aabb: collision::Aabb,
        visit: impl FnMut(u32),
    ) {
        self.grid.for_each_candidate(filter, aabb, visit);
    }

    pub(crate) fn prism(&self, index: u32) -> Option<&ParticlePrism> {
        self.prisms.get(index as usize)
    }
}

impl Default for ParticleSpace {
    fn default() -> Self {
        Self::new()
    }
}

fn is_valid_query(from: glam::Vec3, to: glam::Vec3, radius: f32) -> bool {
    from.is_finite() && to.is_finite() && radius.is_finite() && radius > 0.0
}
