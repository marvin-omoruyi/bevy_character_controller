use avian3d::prelude::*;
use bevy::prelude::*;

use super::ControllerState;
use super::sensors::ground_sensor::GroundSensor;

// will serve as the 'orchestrator' for the controllers.
#[derive(Component, Clone)]
#[require(Collider)]
pub struct ControllerRoot {
    pub movement_speed: f32,
    pub movement_intent: Vec3,
    pub facing_intent: Dir3,
    pub state: ControllerState,
}

impl Default for ControllerRoot {
    fn default() -> Self {
        ControllerRoot {
            // will be a multiplier for controllers
            movement_speed: 8., // in m/s
            // norm is 0 to 1, for analogue devices
            movement_intent: Vec3::ZERO,
            // the direction they would like to face, not necessarily where they're
            facing_intent: Dir3::NEG_Z,
            // the state the controller is in rn
            state: ControllerState::Falling,
        }
    }
}

const INPUT_MAPPING: [(KeyCode, Vec3); 4] = [
    (KeyCode::KeyW, Vec3::NEG_Z),
    (KeyCode::KeyA, Vec3::NEG_X),
    (KeyCode::KeyS, Vec3::Z),
    (KeyCode::KeyD, Vec3::X),
];

pub fn input_system(
    _: Commands,
    mut controller_root: Query<&mut ControllerRoot>,
    input: Res<ButtonInput<KeyCode>>,
) {
    let mut intent = Vec3::ZERO;

    for (key, value) in INPUT_MAPPING {
        if input.pressed(key) {
            intent += value
        }
    }

    for mut cr in &mut controller_root {
        cr.movement_intent = intent;
    }
}
