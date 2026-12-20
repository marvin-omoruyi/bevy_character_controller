use avian3d::prelude::*;
use bevy::prelude::*;

use super::ControllerManager;

#[derive(Component, Clone)]
pub struct GroundSensor {
    pub filter: SpatialQueryFilter, // filter
    pub config: ShapeCastConfig,
    pub hit_data: Option<ShapeHitData>,
}

impl Default for GroundSensor {
    fn default() -> Self {
        GroundSensor {
            filter: SpatialQueryFilter::default(),
            config: ShapeCastConfig {
                max_distance: 0.5,
                ..Default::default()
            },
            hit_data: None,
        }
    }
}

pub fn ground_sensor_system(
    mut commands: Commands,
    spatial_query: SpatialQuery,
    mut query: Query<(&Collider, &mut GroundSensor, &Transform), With<ControllerManager>>,
) {
    for (collider, mut sensor, transform) in &mut query {
        let ground_query = spatial_query.cast_shape(
            collider,
            transform.translation,
            transform.rotation,
            Dir3::NEG_Y,
            &sensor.config,
            &sensor.filter,
        );

        match ground_query {
            Some(hit_data) => sensor.hit_data = Some(hit_data),
            None => sensor.hit_data = None,
        }
    }
}

pub fn ground_sensor_scene() -> impl Scene {
    bsn! {
        ShapeCaster {

        }
    }
}
