use avian3d::prelude::*;
use bevy::prelude::*;

mod controller_root;
mod controllers;
mod sensors;

use controllers::*;
use sensors::*;

pub struct CharacterControllerPlugin;

impl Plugin for CharacterControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, controller_root::input_system)
            // adding the plugins that make everything work like yknow
            .add_plugins((ControllerPlugin, SensorPlugin));
    }
}

// the controller. won't include a mesh or anything like that, but for now we will 4 debuging
pub fn character_scene() -> impl Scene {
    bsn! {
        #Character
        // controller manager
        controller_root::ControllerRoot

        // controllers
        controllers::ground_controller::GroundController

        // sensors
        sensors::ground_sensor::GroundSensor

        // physics stuff
        Collider::sphere(1.)
        SleepingDisabled
        RigidBody::Dynamic
        Friction::new(0.0)
        LockedAxes::ROTATION_LOCKED

        // transform
        Transform

        // beauty
        Mesh3d(asset_value(Sphere::new(1.)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::srgba(1., 1., 0., 0.5)))
    }
}

// i want to make this extensible.
// i will implement different actions as traits, like:
// - walk component
// - jump component
// - fall component
// - land component
// etc
