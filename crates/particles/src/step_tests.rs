use super::*;
use crate::space::ParticleSpace;
use crate::types::ParticlePrismId;
use collision::Obb;

fn brute_force(
    space: &ParticleSpace,
    from: Vec3,
    to: Vec3,
    radius: f32,
    filter: LayerFilter,
    ground_y: Option<f32>,
) -> Option<ParticleHit> {
    let mut best = floor_hit(from, to, ground_y);
    for prism in space.prisms() {
        if !prism.filter.interacts(filter) {
            continue;
        }
        if let Some(hit) = prism_hit(prism, from, to, radius, filter) {
            if is_better(&hit, best.as_ref()) {
                best = Some(hit);
            }
        }
    }
    best
}

#[test]
fn broadphase_matches_brute_force_on_a_grid_of_prisms() {
    let mut space = ParticleSpace::with_cell_size(2.0);
    for ix in 0..12 {
        for iz in 0..12 {
            let id = (ix * 12 + iz) as u64 + 1;
            space.add_prism(
                ParticlePrismId(id),
                Obb::new(
                    Vec2::new(ix as f32 * 3.0, iz as f32 * 3.0),
                    Vec2::new(0.4, 0.5),
                    0.0,
                ),
                VerticalInterval::new(0.0, 2.0),
                LayerFilter::same_layer(collision::LayerId(0)),
            );
        }
    }
    let filter = LayerFilter::same_layer(collision::LayerId(0));
    let cases = [
        (Vec3::new(-1.0, 0.5, 0.0), Vec3::new(5.0, 0.5, 0.0)),
        (Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, 0.5, 0.0)),
        (Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 9.0, 0.0)),
        (Vec3::new(20.0, 0.5, 20.0), Vec3::new(-10.0, 0.5, 0.0)),
        (Vec3::new(0.0, 2.5, 0.0), Vec3::new(0.0, 1.0, 0.0)),
    ];
    for (from, to) in cases {
        let fast = space.sweep_internal(from, to, 0.2, filter, Some(0.0)).hit;
        let brute = brute_force(&space, from, to, 0.2, filter, Some(0.0));
        assert_eq!(fast, brute, "from={from:?} to={to:?}");
    }
}
