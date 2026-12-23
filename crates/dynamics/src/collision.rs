//! Deterministic circle-circle separation and collision response.

use crate::body::{BodyId, DynamicBody};
use collision::circle_circle_contact;
use glam::Vec2;

/// Default restitution used for dynamic body pairs.
pub const DEFAULT_RESTITUTION: f32 = 0.15;

/// Contact generated while resolving two dynamic circles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyContact {
    pub a: BodyId,
    pub b: BodyId,
    /// Unit normal from A toward B.
    pub normal: Vec2,
    pub depth: f32,
}

/// Resolve one pair of circles. Layer and vertical filters are checked before
/// any narrow-phase geometry.
pub fn resolve_circle_pair(
    a: &mut DynamicBody,
    b: &mut DynamicBody,
    restitution: f32,
) -> Option<BodyContact> {
    if !a.filter.interacts(b.filter) || !a.interval.overlaps(&b.interval) {
        return None;
    }
    let contact = circle_circle_contact(a.position, a.radius, b.position, b.radius)?;
    let inv_sum = a.inv_mass + b.inv_mass;
    if inv_sum > 0.0 {
        let correction = contact.depth.max(0.0);
        let a_share = a.inv_mass / inv_sum;
        let b_share = b.inv_mass / inv_sum;
        a.position -= contact.normal * (correction * a_share);
        b.position += contact.normal * (correction * b_share);

        let relative_velocity = b.velocity - a.velocity;
        let closing_speed = relative_velocity.dot(contact.normal);
        if closing_speed < 0.0 {
            let impulse = -(1.0 + restitution) * closing_speed / inv_sum;
            a.velocity -= contact.normal * (impulse * a.inv_mass);
            b.velocity += contact.normal * (impulse * b.inv_mass);
        }
    }
    Some(BodyContact {
        a: a.id,
        b: b.id,
        normal: contact.normal,
        depth: contact.depth,
    })
}

/// Resolve all circle pairs in deterministic ascending body-id order.
///
/// The slice is sorted by id first; repeated iterations push chains of
/// overlapping bodies fully apart.
pub fn resolve_body_pairs(
    bodies: &mut [DynamicBody],
    iterations: u32,
    restitution: f32,
) -> Vec<BodyContact> {
    bodies.sort_by_key(|body| body.id);
    let mut contacts = Vec::new();
    let iterations = iterations.max(1);
    for iteration in 0..iterations {
        let mut any = false;
        for i in 0..bodies.len() {
            for j in (i + 1)..bodies.len() {
                let (left, right) = bodies.split_at_mut(j);
                let a = &mut left[i];
                let b = &mut right[0];
                let can_move = a.inv_mass + b.inv_mass > 0.0;
                if let Some(contact) = resolve_circle_pair(a, b, restitution) {
                    if can_move {
                        any = true;
                    }
                    if iteration == 0 {
                        contacts.push(contact);
                    }
                }
            }
        }
        if !any {
            break;
        }
    }
    contacts
}
