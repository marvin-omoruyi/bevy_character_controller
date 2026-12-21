use avian3d::prelude::*;
use bevy::prelude::*;

use crate::character_controller::controller_root::ControllerRoot;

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
                max_distance: 2.5,
                ..Default::default()
            },
            hit_data: None,
        }
    }
}

pub fn system(
    _: Commands,
    spatial_query: SpatialQuery,
    mut query: Query<(Entity, &Collider, &mut GroundSensor, &Transform), With<ControllerRoot>>,
) {
    for (entity, collider, mut sensor, transform) in &mut query {
        // send a shapecast
        let ground_query = spatial_query.cast_shape(
            collider,
            transform.translation,
            transform.rotation,
            Dir3::NEG_Y,
            &sensor.config,
            &SpatialQueryFilter::from_excluded_entities([entity]),
        );

        // store the result in the sensor.
        match ground_query {
            Some(hit_data) => sensor.hit_data = Some(hit_data),
            None => sensor.hit_data = None,
        }
    }
}
