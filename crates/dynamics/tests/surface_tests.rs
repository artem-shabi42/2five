use dynamics::{apply_ground_friction, apply_surface_forces, apply_viscosity};
use glam::Vec2;
use height::SurfaceMaterial;

#[test]
fn ground_friction_stops_without_reversing_and_ignores_mass() {
    let v = Vec2::new(4.0, 0.0);
    let after = apply_ground_friction(v, 1.0, 10.0, 0.1);
    assert!((after.x - 3.0).abs() < 1.0e-5);
    let stopped = apply_ground_friction(Vec2::new(0.5, 0.0), 1.0, 10.0, 0.1);
    assert_eq!(stopped, Vec2::ZERO);
    // Friction is a coefficient * gravity deceleration; mass is not part of it.
    let heavy = apply_surface_forces(v, 100.0, SurfaceMaterial::new(1.0, 0.0), 10.0, 0.1);
    let light = apply_surface_forces(v, 1.0, SurfaceMaterial::new(1.0, 0.0), 10.0, 0.1);
    assert_eq!(heavy, light);
}

#[test]
fn viscosity_depends_on_mass_and_applies_directly_to_velocity() {
    let v = Vec2::new(10.0, 0.0);
    let light = apply_viscosity(v, 1.0, 5.0, 0.1);
    let heavy = apply_viscosity(v, 10.0, 5.0, 0.1);
    assert!(light.length() < heavy.length());
    assert!((heavy.x - 9.5).abs() < 1.0e-5);
    // A very viscous medium cannot reverse velocity in one step.
    let clamped = apply_viscosity(v, 1.0, 1000.0, 0.1);
    assert_eq!(clamped, Vec2::ZERO);
}
