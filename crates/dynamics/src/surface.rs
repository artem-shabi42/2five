//! Naive ground friction and viscosity applied directly to velocity.

use glam::Vec2;
use height::SurfaceMaterial;

/// Apply Coulomb ground friction: a constant deceleration opposite velocity.
///
/// Mass does not participate: `decel = friction * gravity * dt`. The speed is
/// clamped at zero so a body never reverses.
pub fn apply_ground_friction(velocity: Vec2, friction: f32, gravity: f32, dt: f32) -> Vec2 {
    let speed = velocity.length();
    if speed <= 1.0e-8 || friction <= 0.0 || dt <= 0.0 {
        return velocity;
    }
    let decel = friction * gravity.abs() * dt;
    let new_speed = (speed - decel).max(0.0);
    velocity * (new_speed / speed)
}

/// Apply linear viscous drag directly to velocity.
///
/// Mass matters: `a = -viscosity * v / mass`, integrated with a stable clamped
/// factor so a single step cannot reverse the velocity.
pub fn apply_viscosity(velocity: Vec2, mass: f32, viscosity: f32, dt: f32) -> Vec2 {
    if viscosity <= 0.0 || dt <= 0.0 || velocity.length_squared() <= 1.0e-16 {
        return velocity;
    }
    let inv_mass = 1.0 / mass.max(1.0e-6);
    let factor = (1.0 - viscosity * dt * inv_mass).clamp(0.0, 1.0);
    velocity * factor
}

/// Apply both ground friction and viscous drag for one fixed step.
pub fn apply_surface_forces(
    velocity: Vec2,
    mass: f32,
    material: SurfaceMaterial,
    gravity: f32,
    dt: f32,
) -> Vec2 {
    let friction = material.friction.max(0.0);
    let viscosity = material.viscosity.max(0.0);
    let after_friction = apply_ground_friction(velocity, friction, gravity, dt);
    apply_viscosity(after_friction, mass, viscosity, dt)
}
