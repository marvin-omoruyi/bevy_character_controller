use avian3d::prelude::*;
use bevy::prelude::*;

mod abilities;
mod controller_root;
mod controllers;
mod sensors;

use abilities::*;
use controllers::*;
use sensors::*;

pub struct CharacterControllerPlugin;

impl Plugin for CharacterControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, controller_root::input_system)
            .add_systems(PreUpdate, controller_state_machine)
            // adding the plugins that make everything work like yknow
            .add_plugins((ControllerPlugin, SensorPlugin, AbilityPlugin));
    }
}

// states of the controller
#[derive(Clone, Copy, PartialEq, std::fmt::Debug)]
pub enum ControllerState {
    Walking,
    Jumping,
    Falling,
    Inactive,
}

pub fn controller_state_machine(
    mut commands: Commands,
    mut query: Query<(
        &mut controller_root::ControllerRoot,
        &ground_sensor::GroundSensor,
        &jump_ability::JumpAbility,
        Forces,
    )>,
) {
    for (mut controller_root, ground_sensor, jump_ability, forces) in &mut query {
        let old_state = controller_root.state;

        let new_state;

        if ground_sensor.hit_data == None {
            new_state = ControllerState::Falling
        } else {
            if jump_ability.active == true {
                new_state = ControllerState::Jumping
            } else {
                new_state = ControllerState::Walking
            }
        }

        // no reassigning just to avoid nonsense idk
        if new_state == old_state {
            continue;
        } else {
            println!("new state {:?}", new_state);
            controller_root.state = new_state;
        }
    }
}

// the controller. won't include a mesh or anything like that, but for now we will 4 debuging
pub fn character_scene() -> impl Scene {
    bsn! {
        #Character
        // controller manager
        controller_root::ControllerRoot

        // controllers
        ground_controller::GroundController
        air_controller::AirController

        // sensors
        ground_sensor::GroundSensor

        // abilities
        jump_ability::JumpAbility

        // physics stuff
        Collider::sphere(1.)
        SleepingDisabled
        RigidBody::Dynamic
        Friction::new(1.)
        LockedAxes::ROTATION_LOCKED

        // transform
        Transform

        // beauty
        Mesh3d(asset_value(Sphere::new(0.5)))
        MeshMaterial3d<StandardMaterial>(asset_value(Color::srgba(1., 0., 0., 1.)))
    }
}

// i want to make this extensible.
// i will implement different actions as traits, like:
// - walk component
// - jump component
// - fall component
// - land component
// etc
