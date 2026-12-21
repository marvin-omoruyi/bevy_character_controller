use bevy::prelude::*;

pub mod jump_ability;

pub struct AbilityPlugin;

impl Plugin for AbilityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, jump_ability::jump_system);
    }
}
