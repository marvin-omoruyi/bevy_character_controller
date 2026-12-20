use avian3d::prelude::*;
use bevy::prelude::*;

mod ground_sensor;
mod walk;

pub struct CharacterControllerPlugin;

impl Plugin for CharacterControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, char_controller)
            .add_systems(Startup, walk::walk_system);
    }
}

fn char_controller(mut commands: Commands) {
    commands.spawn_scene(character_scene());
}

// will serve as the 'orchestrator' for the controllers.
#[derive(Component, Clone)]
#[require(Collider)]
pub struct ControllerManager {
    pub movement_speed: f32,
    pub movement_intent: Vec3,
    pub facing_intent: Dir3,
}

impl Default for ControllerManager {
    fn default() -> Self {
        ControllerManager {
            // will be a multiplier for controllers
            movement_speed: 2.5, // in m/s
            // norm is 0 to 1, for analogue devices
            movement_intent: Vec3::ZERO,
            // the direction they would like to face, not necessarily where they're
            facing_intent: Dir3::NEG_Z,
        }
    }
}

// the controller. won't include a mesh or anything like that, but for now we will 4 debuging
pub fn character_scene() -> impl Scene {
    bsn! {
        #Character
        // controller stuff
        ControllerManager

        // sensors
        ground_sensor::GroundSensor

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
        MeshMaterial3d<StandardMaterial>(asset_value(Color::srgba(1., 0., 0., 0.5)))
    }
}

// i want to make this extensible.
// i will implement different actions as traits, like:
// - walk component
// - jump component
// - fall component
// - land component
// etc
