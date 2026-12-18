use avian3d::prelude::*;
use bevy::prelude::*;

pub struct CharacterControllerPlugin;

impl Plugin for CharacterControllerPlugin {
    fn build(&self, app: &mut App) {}
}

#[derive(Component)]
pub struct CharacterController {
    pub movement_speed: f32,
    pub facing_direction: Vec3,
    pub collider: Collider,
}

// i want to make this extensible.
// i will implement different actions as traits, like:
// - walk component
// - jump component
// - fall component
// - land component
// etc
