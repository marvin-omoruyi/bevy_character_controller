use avian3d::prelude::*;
use bevy::prelude::*;

pub fn floor_scene() -> impl Scene {
    bsn! {
        RigidBody::Static
        Collider::cuboid(100., 1., 100.)
    }
}
