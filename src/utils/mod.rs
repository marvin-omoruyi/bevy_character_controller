use avian3d::prelude::*;
use bevy::prelude::*;

pub fn floor_scene() -> impl Scene {
    bsn! {
        RigidBody::Static
        Collider::cuboid(1., 1., 1.)

        Mesh3d(asset_value(Cuboid::new(1., 1., 1.)))
        MeshMaterial3d::<StandardMaterial>(asset_value( Color::srgb(0.2, 0.5, 0.9)))

        Transform {
            translation: Vec3::new(0., -5., 0.),
            scale: Vec3::new(100., 1., 100.)
        }
    }
}

pub fn light_scene() -> impl Scene {
    let transform = Transform::from_xyz(0., 50., 0.).looking_at(Vec3::ZERO, Vec3::Z);

    bsn! {
        DirectionalLight
        transform
    }
}
