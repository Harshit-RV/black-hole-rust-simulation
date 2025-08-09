//! A 2D black hole simulation demonstrating gravitational lensing.
//!
//! This example shows:
//! - A black hole in the center with strong gravity
//! - Light rays coming from the left that curve around the black hole
//! - Real-time physics simulation of light bending due to gravity
//! - Visual effects including an event horizon and accretion disk

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (update_light_rays, cleanup_old_rays, spawn_light_rays),
        )
        .run();
}

#[derive(Component)]
struct BlackHole {
    mass: f32,
    radius: f32,
}

#[derive(Component)]
struct LightRay {
    velocity: Vec2,
    trail_positions: Vec<Vec2>,
    lifetime: f32,
    max_lifetime: f32,
}

#[derive(Component)]
struct AccretionDisk;

#[derive(Resource)]
struct SpawnTimer(Timer);

const GRAVITATIONAL_CONSTANT: f32 = 50000.0;
const LIGHT_SPEED: f32 = 200.0;
const BLACK_HOLE_MASS: f32 = 100.0;
const BLACK_HOLE_RADIUS: f32 = 30.0;
const LIGHT_RAY_SPAWN_INTERVAL: f32 = 0.3;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Camera
    commands.spawn(Camera2d);

    // Black hole (event horizon)
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(BLACK_HOLE_RADIUS))),
        MeshMaterial2d(materials.add(Color::BLACK)),
        Transform::from_xyz(0.0, 0.0, 1.0),
        BlackHole {
            mass: BLACK_HOLE_MASS,
            radius: BLACK_HOLE_RADIUS,
        },
    ));

    // Accretion disk (visual effect around black hole)
    commands.spawn((
        Mesh2d(meshes.add(Annulus::new(
            BLACK_HOLE_RADIUS + 5.0,
            BLACK_HOLE_RADIUS + 25.0,
        ))),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 0.5, 0.0, 0.3))),
        Transform::from_xyz(0.0, 0.0, 0.5),
        AccretionDisk,
    ));

    // Spawn timer resource
    commands.insert_resource(SpawnTimer(Timer::from_seconds(
        LIGHT_RAY_SPAWN_INTERVAL,
        TimerMode::Repeating,
    )));

    // Title
    // commands.spawn((
    //     Text::new("Black Hole 2D Simulation\nLight rays bend around the black hole due to gravity\nWatch the gravitational lensing effect!"),
    //     Node {
    //         position_type: PositionType::Absolute,
    //         top: Val::Px(12.0),
    //         left: Val::Px(12.0),
    //         ..default()
    //     },
    //     TextColor(Color::WHITE),
    // ));
}

fn spawn_light_rays(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut spawn_timer: ResMut<SpawnTimer>,
    time: Res<Time>,
) {
    spawn_timer.0.tick(time.delta());

    if spawn_timer.0.just_finished() {
        // Spawn multiple light rays at different heights
        for i in -12..=12 {
            let x = i as f64 * 1.0;
            let y_offset = x as f32 * 60.0;
            let start_x = -500.0;

            // Create a small circle for the light ray
            commands.spawn((
                Mesh2d(meshes.add(Circle::new(0.0))),
                MeshMaterial2d(materials.add(Color::srgba(1.0, 1.0, 0.8, 0.9))),
                Transform::from_xyz(start_x, y_offset, 2.0),
                LightRay {
                    velocity: Vec2::new(LIGHT_SPEED, 0.0),
                    trail_positions: vec![Vec2::new(start_x, y_offset)],
                    lifetime: 0.0,
                    max_lifetime: 8.0,
                },
            ));
        }
    }
}

fn update_light_rays(
    mut commands: Commands,
    mut light_ray_query: Query<(Entity, &mut Transform, &mut LightRay)>,
    black_hole_query: Query<&Transform, (With<BlackHole>, Without<LightRay>)>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let dt = time.delta_secs();

    if let Ok(black_hole_transform) = black_hole_query.single() {
        let black_hole_pos = black_hole_transform.translation.truncate();

        for (entity, mut transform, mut light_ray) in light_ray_query.iter_mut() {
            light_ray.lifetime += dt;

            // Remove ray if it's too old
            if light_ray.lifetime > light_ray.max_lifetime {
                commands.entity(entity).despawn();
                continue;
            }

            let current_pos = transform.translation.truncate();
            let distance_to_black_hole = current_pos.distance(black_hole_pos);

            // If too close to black hole, ray gets absorbed
            if distance_to_black_hole < BLACK_HOLE_RADIUS {
                commands.entity(entity).despawn();
                continue;
            }

            // Calculate gravitational force
            let direction_to_black_hole = (black_hole_pos - current_pos).normalize();
            let gravitational_force =
                GRAVITATIONAL_CONSTANT * BLACK_HOLE_MASS / (distance_to_black_hole.powi(2));

            // Apply gravitational acceleration to velocity
            let acceleration = direction_to_black_hole * gravitational_force * dt;
            light_ray.velocity += acceleration;

            // Limit velocity to simulate light speed
            if light_ray.velocity.length() > LIGHT_SPEED * 1.5 {
                light_ray.velocity = light_ray.velocity.normalize() * LIGHT_SPEED * 1.5;
            }

            // Update position
            let new_pos = current_pos + light_ray.velocity * dt;
            transform.translation = new_pos.extend(transform.translation.z);

            // Add current position to trail
            light_ray.trail_positions.push(new_pos);

            // Limit trail length
            if light_ray.trail_positions.len() > 50 {
                light_ray.trail_positions.remove(0);
            }

            // Create trail effect by spawning small particles
            if light_ray.trail_positions.len() > 1 {
                let trail_len = light_ray.trail_positions.len();
                if trail_len > 2 {
                    let prev_pos = light_ray.trail_positions[trail_len - 2];

                    // Spawn a trail particle
                    commands.spawn((
                        Mesh2d(meshes.add(Circle::new(1.0))),
                        MeshMaterial2d(materials.add(Color::srgba(1.0, 1.0, 0.6, 0.4))),
                        Transform::from_xyz(prev_pos.x, prev_pos.y, 1.5),
                        TrailParticle {
                            lifetime: 0.0,
                            max_lifetime: 0.5,
                        },
                    ));
                }
            }
        }
    }
}

#[derive(Component)]
struct TrailParticle {
    lifetime: f32,
    max_lifetime: f32,
}

fn cleanup_old_rays(
    mut commands: Commands,
    mut trail_query: Query<(Entity, &mut TrailParticle)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();

    for (entity, mut trail) in trail_query.iter_mut() {
        trail.lifetime += dt;
        if trail.lifetime > trail.max_lifetime {
            commands.entity(entity).despawn();
        }
    }
}
