// Units are metres btw, kinda important

// based off of roblox's humanoid character controller bc i like it
// also this script is entirely claude made, bugs and all. sonnet 5.5.
// this script will be replaced by a real working character controller by ME soon
use avian3d::prelude::*;
use bevy::prelude::*;

use crate::utils::{floor_scene, light_scene};

mod character_controller;
mod utils;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            character_controller::CharacterControllerPlugin,
        ))
        .insert_resource(Gravity(Vec3::NEG_Y * 9.81))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn_scene(floor_scene());
    commands.spawn_scene(light_scene());

    // a camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 10.0, 25.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn_scene(character_controller::character_scene());
}
