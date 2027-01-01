use collision::{LayerFilter, LayerId, Obb};
use glam::{Vec2, Vec3};
use height::VerticalInterval;
use particles::{
    ParticleBody, ParticleHitKind, ParticlePrismId, ParticleSpace, ParticleStepConfig,
};

fn layer(index: u32) -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(index))
}

fn wall_space() -> ParticleSpace {
    let mut space = ParticleSpace::new();
    // Wall from x=2..2.4, z=-5..5, height 0..3.
    space.add_prism(
        ParticlePrismId(10),
        Obb::new(Vec2::new(2.2, 0.0), Vec2::new(0.2, 5.0), 0.0),
        VerticalInterval::new(0.0, 3.0),
        layer(0),
    );
    // House roof x=-3..-1, z=-2..2, top 2.
    space.add_prism(
        ParticlePrismId(20),
        Obb::new(Vec2::new(-2.0, 0.0), Vec2::new(1.0, 2.0), 0.0),
        VerticalInterval::new(0.0, 2.0),
        layer(0),
    );
    space
}

#[test]
fn side_hit_has_normal_point_and_toi() {
    let space = wall_space();
    let from = Vec3::new(0.0, 1.0, 0.0);
    let to = Vec3::new(4.0, 1.0, 0.0);
    let hit = space
        .sweep_particle(from, to, 0.25, layer(0), None)
        .expect("wall hit");
    assert_eq!(hit.kind, ParticleHitKind::Side);
    assert_eq!(hit.collider, Some(ParticlePrismId(10)));
    assert!(hit.normal.x < -0.99 && hit.normal.y == 0.0 && hit.normal.z.abs() < 1e-4);
    // Contact at wall left face x=2.0, center at x=2.0-radius => toi=(1.75)/4.
    assert!((hit.point.x - 2.0).abs() < 1e-3, "point={:?}", hit.point);
    assert!((hit.point.y - 1.0).abs() < 1e-4);
    assert!((hit.toi - 1.75 / 4.0).abs() < 1e-3, "toi={}", hit.toi);
}

#[test]
fn particle_above_top_passes_side_but_hits_roof_from_above() {
    let space = wall_space();
    // Above wall top: no side collision while flying horizontally.
    assert!(space
        .sweep_particle(
            Vec3::new(0.0, 3.5, 0.0),
            Vec3::new(4.0, 3.5, 0.0),
            0.25,
            layer(0),
            None
        )
        .is_none());
    // Above roof footprint, falling down: roof hit at top y=2.
    let roof = space
        .sweep_particle(
            Vec3::new(-2.0, 4.0, 0.0),
            Vec3::new(-2.0, 0.0, 0.0),
            0.25,
            layer(0),
            Some(0.0),
        )
        .expect("roof hit");
    assert_eq!(roof.kind, ParticleHitKind::Roof);
    assert_eq!(roof.collider, Some(ParticlePrismId(20)));
    assert!(roof.normal.y > 0.99 && roof.normal.x == 0.0 && roof.normal.z == 0.0);
    assert!((roof.point.y - 2.0).abs() < 1e-5);
    assert!((roof.toi - 0.5).abs() < 1e-4, "toi={}", roof.toi);
}

#[test]
fn floor_layers_and_invalid_inputs_are_safe() {
    let space = wall_space();
    // Floor is below wall and catches falling particle.
    let floor = space
        .sweep_particle(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            0.2,
            layer(0),
            Some(0.0),
        )
        .expect("floor hit");
    assert_eq!(floor.kind, ParticleHitKind::Floor);
    assert_eq!(floor.collider, None);
    assert!(floor.normal.y > 0.99);
    assert!((floor.toi - 0.5).abs() < 1e-4);

    // Different layer never hits the wall.
    assert!(space
        .sweep_particle(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(4.0, 1.0, 0.0),
            0.25,
            layer(1),
            None
        )
        .is_none());
    // Invalid/non-finite/zero-radius inputs are safe no-ops.
    assert!(space
        .sweep_particle(
            Vec3::new(f32::NAN, 0.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            0.2,
            layer(0),
            None
        )
        .is_none());
    assert!(space
        .sweep_particle(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(4.0, 1.0, 0.0),
            0.0,
            layer(0),
            None
        )
        .is_none());
    assert!(space
        .sweep_particle(
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            0.2,
            layer(0),
            None
        )
        .is_none());
}

#[test]
fn step_integrates_bounces_stops_and_avoids_tunneling() {
    let space = wall_space();
    let filter = layer(0);
    let mut body = ParticleBody::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(50.0, 0.0, 0.0), 0.2);
    let config = ParticleStepConfig {
        restitution: 0.5,
        filter,
        ..Default::default()
    };
    let events = space.step_particle(&mut body, 0.1, &config);
    assert!(!events.is_empty());
    assert!(events.iter().any(|hit| hit.kind == ParticleHitKind::Side));
    assert!(
        body.velocity.x < 0.0,
        "particle must bounce: {:?}",
        body.velocity
    );
    assert!(body.position.x < 1.8, "no tunneling: {:?}", body.position);
    assert!(
        body.position.x > -0.5,
        "bounced back within step: {:?}",
        body.position
    );

    // Floor bounce then settle with restitution 0.
    let mut body = ParticleBody::new(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, -5.0, 0.0), 0.2);
    let config = ParticleStepConfig {
        gravity: 10.0,
        ground_y: Some(0.0),
        restitution: 0.4,
        filter,
        ..Default::default()
    };
    let events = space.step_particle(&mut body, 0.1, &config);
    assert!(
        events.iter().any(|hit| hit.kind == ParticleHitKind::Floor),
        "events={:?}",
        events
    );
    assert!(body.velocity.y > 0.0, "floor bounce: {:?}", body.velocity);
    let stop = ParticleStepConfig {
        restitution: 0.0,
        gravity: 0.0,
        ground_y: Some(0.0),
        ..config
    };
    let mut settled = ParticleBody::new(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, -5.0, 0.0), 0.2);
    space.step_particle(&mut settled, 0.1, &stop);
    assert_eq!(settled.velocity.y, 0.0);
    assert!(settled.position.y >= 0.0 && settled.position.y < 0.01);
}

#[test]
fn step_is_deterministic_and_bounded_on_many_prisms() {
    let mut space = ParticleSpace::with_cell_size(4.0);
    for ix in 0..36 {
        for iz in 0..36 {
            let id = (ix * 36 + iz) as u64 + 1;
            space.add_prism(
                ParticlePrismId(id),
                Obb::new(
                    Vec2::new(ix as f32 * 3.0, iz as f32 * 3.0),
                    Vec2::new(0.35, 0.35),
                    0.0,
                ),
                VerticalInterval::new(0.0, 2.0),
                layer(0),
            );
        }
    }
    assert_eq!(space.prism_count(), 1296);
    let filter = layer(0);
    let from = Vec3::new(0.0, 1.0, 0.0);
    let to = Vec3::new(2.5, 1.0, 0.0);
    let a = space.sweep_particle_with_stats(from, to, 0.15, filter, None);
    let b = space.sweep_particle_with_stats(from, to, 0.15, filter, None);
    assert_eq!(a, b, "deterministic sweep");
    assert!(
        a.candidates_checked < 32,
        "broadphase must stay local, checked={}",
        a.candidates_checked
    );
    let mut total = 0usize;
    for i in 0..1000 {
        let x = (i % 36) as f32 * 3.0 - 1.0;
        let z = ((i / 36) % 36) as f32 * 3.0;
        let stats = space.sweep_particle_with_stats(
            Vec3::new(x, 1.0, z),
            Vec3::new(x + 1.0, 1.0, z),
            0.15,
            filter,
            None,
        );
        total += stats.candidates_checked;
    }
    assert!(total < 1000 * 32, "bounded total candidates: {total}");
}

#[test]
fn step_events_are_deterministic_between_runs() {
    let space = wall_space();
    let config = ParticleStepConfig {
        gravity: 15.0,
        drag: 0.5,
        ground_y: Some(0.0),
        restitution: 0.3,
        tangential_damping: 0.2,
        filter: layer(0),
    };
    let run = || {
        let mut body = ParticleBody::new(Vec3::new(0.0, 3.0, 0.0), Vec3::new(8.0, 2.0, 0.5), 0.2);
        let mut log = Vec::new();
        for _ in 0..60 {
            let events = space.step_particle(&mut body, 1.0 / 60.0, &config);
            log.push((body, events));
        }
        log
    };
    assert_eq!(run(), run());
}
