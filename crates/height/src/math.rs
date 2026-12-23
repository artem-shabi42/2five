//! Pure vertical math helpers. All policy values are passed by the caller.

/// Proportional smoothing: `factor = min(1, rate * dt)`.
pub fn smoothing_step(current: f32, target: f32, rate_per_second: f32, dt: f32) -> f32 {
    let factor = (rate_per_second * dt.max(0.0)).clamp(0.0, 1.0);
    current + (target - current) * factor
}

/// Integrate vertical motion under downward gravity (Y is up).
///
/// Returns `(new_y, new_velocity)`. Does not decide when a body lands; the
/// caller compares `new_y` with its support surface.
pub fn gravity_integrate(y: f32, velocity_y: f32, gravity: f32, dt: f32) -> (f32, f32) {
    let dt = dt.max(0.0);
    let new_velocity = velocity_y - gravity * dt;
    (y + new_velocity * dt, new_velocity)
}
