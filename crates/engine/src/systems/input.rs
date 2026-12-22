//! Movement intent system.

use crate::components::{MoveIntent, PhysicsBody};
use bevy::prelude::Query;

pub fn apply_move_intent(mut query: Query<(&mut PhysicsBody, &MoveIntent)>) {
    for (mut body, intent) in &mut query {
        if body.kinematic {
            body.velocity = intent.direction.normalize_or_zero() * intent.speed;
        }
    }
}
