use bevy::prelude::*;

pub mod ground_sensor;

pub struct SensorPlugin;

impl Plugin for SensorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (ground_sensor::system));
    }
}
