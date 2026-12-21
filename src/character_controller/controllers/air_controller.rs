use avian3d::prelude::*;
use bevy::prelude::*;

use crate::character_controller::ControllerState;
use crate::character_controller::controller_root::ControllerRoot;

#[derive(Component, Clone)]
pub struct AirController {
    speed_multiplier: f32,
    max_acceleration: f32,
}

impl Default for AirController {
    fn default() -> Self {
        AirController {
            speed_multiplier: 1.,
            max_acceleration: 30.,
        }
    }
}

pub fn system(
    mut commands: Commands,
    mut query: Query<(&ControllerRoot, &AirController, Forces)>,
    time: Res<Time>,
) {
    for (controller_root, air_controller, mut forces) in &mut query {
        // only run if we are in the walking state
        if controller_root.state != ControllerState::Falling {
            continue;
        }

        //
        // WALKING SYSTEM, same as the ground controller lol
        // we clamp the acceleration so they dont move as easily
        let target_speed = controller_root.movement_speed * air_controller.speed_multiplier;
        let target_move = controller_root.movement_intent * target_speed;

        let current_velocity = forces.linear_velocity();

        // we dont care about the y axis for now. l8r ill fix it for diff gravity
        let xz_velocity = Vec3::new(current_velocity.x, 0.0, current_velocity.z);

        let acceleration = (target_move - xz_velocity) / time.delta_secs();
        let clamped_acceleration = acceleration.clamp_length_max(air_controller.max_acceleration);

        forces.apply_linear_acceleration(clamped_acceleration);
    }
}
