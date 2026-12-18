// Cargo.toml: bevy = "0.20", avian3d = "0.8"
// Units are Roblox studs. WASD to move, hold Space to jump.

// based off of roblox's humanoid character controller bc i like it
// also this script is entirely claude made, bugs and all. sonnet 5.5.
// this script will be replaced by a real working character controller by ME soon
use avian3d::prelude::*;
use bevy::prelude::*;

mod character_controller;

#[derive(Component)]
struct Humanoid {
    walk_speed: f32,
    jump_height: f32,
    hip_height: f32,
    max_slope: f32,     // radians
    jump_cooldown: f32, // ground sensing is off while this is > 0
}

const HALF_HEIGHT: f32 = 1.0; // half of the 2x2x1 root part
const SENSOR_HALF: f32 = 0.05;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default().with_length_unit(3.57),
        ))
        .insert_resource(Gravity(Vec3::NEG_Y * 196.2))
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, control)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Humanoid {
            walk_speed: 16.0,
            jump_height: 7.2,
            hip_height: 2.0,
            max_slope: 89f32.to_radians(),
            jump_cooldown: 0.0,
        },
        RigidBody::Dynamic,
        Collider::cuboid(2.0, 2.0, 1.0),
        LockedAxes::ROTATION_LOCKED,
        Friction::new(0.0),
        SleepingDisabled,
        Transform::from_xyz(0.0, 6.0, 0.0),
        Mesh3d(meshes.add(Cuboid::new(2.0, 2.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.5, 0.9))),
    ));
    // floor and a step
    for (size, pos) in [
        (Vec3::new(80.0, 1.0, 80.0), Vec3::new(0.0, -0.5, 0.0)),
        (Vec3::new(8.0, 1.5, 8.0), Vec3::new(0.0, 0.75, -12.0)),
    ] {
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Transform::from_translation(pos),
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(materials.add(Color::srgb(0.4, 0.4, 0.4))),
        ));
    }
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 35.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    gravity: Res<Gravity>,
    spatial: SpatialQuery,
    mut bodies: Query<(Entity, &mut Humanoid, &ComputedMass, &mut Transform, Forces)>,
) {
    let dt = time.delta_secs();
    let axis = |neg, pos| keys.pressed(pos) as i32 as f32 - keys.pressed(neg) as i32 as f32;
    // World-relative input; swap in your camera's yaw for Roblox-style movement.
    let wish = Vec3::new(
        axis(KeyCode::KeyA, KeyCode::KeyD),
        0.0,
        axis(KeyCode::KeyW, KeyCode::KeyS),
    )
    .normalize_or_zero();

    for (entity, mut humanoid, mass, mut transform, mut forces) in &mut bodies {
        humanoid.jump_cooldown = (humanoid.jump_cooldown - dt).max(0.0);
        let velocity = forces.linear_velocity();
        let ride_height = HALF_HEIGHT + humanoid.hip_height;

        // 1. Sense the floor with a flat box cast from the root's center.
        let ground = (humanoid.jump_cooldown == 0.0)
            .then(|| {
                spatial.cast_shape(
                    &Collider::cuboid(1.8, SENSOR_HALF * 2.0, 0.9),
                    transform.translation,
                    transform.rotation,
                    Dir3::NEG_Y,
                    &ShapeCastConfig::from_max_distance(ride_height + 0.5),
                    &SpatialQueryFilter::from_excluded_entities([entity]),
                )
            })
            .flatten()
            .filter(|hit| hit.normal1.angle_between(Vec3::Y) <= humanoid.max_slope);

        // 2. Spring-damper holds the root at hip height and cancels gravity.
        if let Some(hit) = ground {
            let error = ride_height - (hit.distance + SENSOR_HALF);
            let lift = error * 900.0 - velocity.y * 60.0 - gravity.0.y;
            forces.apply_linear_acceleration(Vec3::Y * lift);
        }

        // 3. Drive horizontal velocity toward the target, with less control in air.
        let flat = Vec3::new(velocity.x, 0.0, velocity.z);
        let limit = if ground.is_some() { 250.0 } else { 80.0 };
        let accel = ((wish * humanoid.walk_speed - flat) / dt).clamp_length_max(limit);
        forces.apply_linear_acceleration(accel);

        // 4. Jump: set vertical speed to what reaches jump_height.
        if ground.is_some() && keys.pressed(KeyCode::Space) {
            let speed = (2.0 * -gravity.0.y * humanoid.jump_height).sqrt();
            forces.apply_linear_impulse(Vec3::Y * mass.value() * (speed - velocity.y));
            humanoid.jump_cooldown = 0.2;
        }

        // 5. AutoRotate: turn to face the movement direction.
        if wish != Vec3::ZERO {
            let target = Transform::IDENTITY.looking_to(wish, Vec3::Y).rotation;
            transform.rotation = transform.rotation.slerp(target, (15.0 * dt).min(1.0));
        }
    }
}
