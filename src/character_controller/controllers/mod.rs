use bevy::prelude::*;

pub mod air_controller;
pub mod ground_controller;

pub struct ControllerPlugin;

impl Plugin for ControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (ground_controller::system, air_controller::system),
        );
    }
}
