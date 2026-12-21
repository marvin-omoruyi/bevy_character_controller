use avian3d::prelude::*;
use bevy::prelude::*;

use crate::character_controller::{
    ControllerState, controller_root::ControllerRoot,
    controllers::ground_controller::GroundController,
};

#[derive(Component, Clone)]
pub struct JumpAbility {
    pub linear_force: f32,
    pub active: bool,
}

impl Default for JumpAbility {
    fn default() -> Self {
        JumpAbility {
            linear_force: 10.,
            active: false,
        }
    }
}

pub fn jump_system(
    mut commands: Commands,
    mut query: Query<(&ControllerRoot, &mut JumpAbility, Forces)>,
    input: Res<ButtonInput<KeyCode>>,
) {
    for (controller_root, mut jump_ability, mut forces) in &mut query {
        if controller_root.state == ControllerState::Jumping {
            forces.apply_linear_impulse(Vec3::new(0., jump_ability.linear_force, 0.));
        }

        if input.pressed(KeyCode::Space) {
            // remove the ground controller when jumping
            jump_ability.active = true;
        } else {
            jump_ability.active = false;
        }
    }
}
