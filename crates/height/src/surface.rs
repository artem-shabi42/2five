//! Surface material parameters and physical roles for height areas.

/// Physical response of a walkable surface.
///
/// The height crate only stores these values. Friction and viscosity math is
/// implemented by the dynamics crate and applied by the engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceMaterial {
    /// Coulomb friction coefficient; `0.0` is frictionless ice, `1.0` is a
    /// normal dry surface.
    pub friction: f32,
    /// Viscous drag coefficient. Applied directly to a grounded body's
    /// velocity and divided by body mass by the dynamics crate.
    pub viscosity: f32,
}

impl Default for SurfaceMaterial {
    fn default() -> Self {
        Self {
            friction: 1.0,
            viscosity: 0.0,
        }
    }
}

impl SurfaceMaterial {
    pub const fn new(friction: f32, viscosity: f32) -> Self {
        Self {
            friction,
            viscosity,
        }
    }

    pub const fn frictionless() -> Self {
        Self {
            friction: 0.0,
            viscosity: 0.0,
        }
    }

    pub const fn ice() -> Self {
        Self {
            friction: 0.05,
            viscosity: 0.0,
        }
    }
}

/// Whether a height area participates in physical collision/support queries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceRole {
    /// Collision surface: used for collider support, friction and visuals.
    #[default]
    Collision,
    /// Decorative elevation: only affects the visual/model height.
    VisualOnly,
}
