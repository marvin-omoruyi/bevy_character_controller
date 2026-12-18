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
    commands.spawn_scene(controller_scene());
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
            movement_speed: 2.5,

            // norm is 0 to 1
            movement_intent: Vec3::ZERO,
            facing_intent: Dir3::NEG_Z,
        }
    }
}

// the controller. won't include a mesh or anything like that, but for now we will 4 debuging
pub fn controller_scene() -> impl Scene {
    bsn! {
        // controller
        ControllerManager

        // physics stuff
        Collider::sphere(1.)
        SleepingDisabled
        RigidBody::Dynamic
        Friction::new(0.0)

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
