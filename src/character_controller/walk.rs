use avian3d::prelude::*;
use bevy::prelude::*;

use super::ControllerManager;

// controller for when the player is o the ground.
#[derive(Component)]
#[require(ControllerManager)]
pub struct GroundController {
    speed_multiplier: f32, // multiplier for the controller manager movement_speed
    max_acceleration: f32, // the max acceleration that can be reach to reach max speed
}

impl Default for GroundController {
    fn default() -> Self {
        GroundController {
            speed_multiplier: 1.,
            max_acceleration: 1.,
        }
    }
}

// forces is a QueryData, and NOT a Component.. apparently... idk why but o.k
pub fn walk_system(
    _: Commands,
    mut query: Query<(&ControllerManager, &GroundController, Forces)>,
    time: Res<Time>,
) {
    for (controller_manager, ground_controller, mut forces) in &mut query {
        let target_speed = controller_manager.movement_speed * ground_controller.speed_multiplier;
        let target_move = controller_manager.movement_intent * target_speed;

        let current_velociy = forces.linear_velocity();
        // we dont care about the y axis for now. l8r ill fix it for diff gravity
        let xz_velocity = Vec3::new(current_velociy.x, 0.0, current_velociy.z);

        let acceleration = (target_move - xz_velocity) / time.delta_secs();
        let clamped_acceleration =
            acceleration.clamp_length_max(ground_controller.max_acceleration);

        // acceleration is clamped so that they dont go from not moving to instantly full speed
        forces.apply_linear_acceleration(clamped_acceleration);
    }
}
