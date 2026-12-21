use avian3d::prelude::*;
use bevy::prelude::*;

use crate::character_controller::ControllerState;
use crate::character_controller::controller_root::ControllerRoot;
use crate::character_controller::sensors::ground_sensor::GroundSensor;

// controller for when the player is o the ground.
#[derive(Component, Clone)]
#[require(ControllerRoot)]
pub struct GroundController {
    speed_multiplier: f32, // multiplier for the controller manager movement_speed
    max_acceleration: f32, // the max acceleration that can be reach to reach max speed
    spring_omega: f32,     // for the critical damping that we need to make the character float
    float_height: f32,     // how far from the center of the collider we float above the ground
}

impl Default for GroundController {
    fn default() -> Self {
        GroundController {
            speed_multiplier: 1.,
            max_acceleration: 100.,
            spring_omega: 30.,
            float_height: 2.,
        }
    }
}

// forces is a QueryData, and NOT a Component.. apparently... idk why but o.k
pub fn system(
    mut commands: Commands,
    mut query: Query<(&ControllerRoot, &GroundController, &GroundSensor, Forces)>,
    gravity: Res<Gravity>,
    time: Res<Time>,
) {
    for (controller_root, ground_controller, ground_sensor, mut forces) in &mut query {
        // only run if we are in the walking state
        if controller_root.state != ControllerState::Walking {
            continue;
        }

        let hit = ground_sensor.hit_data.unwrap();

        //
        // FLOATING SYSTEM
        // This works by applying critical damping, to return to equilibrium asap, no oscillating

        // the signed distance between the
        let gap = ground_controller.float_height - hit.distance;
        let omega_squared = ground_controller.spring_omega.powf(2.);
        let c = 2. * ground_controller.spring_omega; // critical damping part i guess
        let velocity_y = forces.linear_velocity().y;

        let acceleration = gap * omega_squared - velocity_y * c - gravity.0.y;
        forces.apply_linear_acceleration(acceleration * Vec3::Y);

        //
        // WALKING SYSTEM
        // we clamp the acceleration so they dont go from stationary to moving at full speed immediately
        let target_speed = controller_root.movement_speed * ground_controller.speed_multiplier;
        let target_move = controller_root.movement_intent * target_speed;

        let current_velocity = forces.linear_velocity();

        // we dont care about the y axis for now. l8r ill fix it for diff gravity
        let xz_velocity = Vec3::new(current_velocity.x, 0.0, current_velocity.z);

        let acceleration = (target_move - xz_velocity) / time.delta_secs();
        let clamped_acceleration =
            acceleration.clamp_length_max(ground_controller.max_acceleration);

        forces.apply_linear_acceleration(clamped_acceleration);
    }
}
