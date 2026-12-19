use bevy::prelude::*;

const TRACK_WIDTH: f32 = 12.0;

#[derive(Component)]
struct PlayerCar;

#[derive(Component)]
struct WheelVisual;

#[derive(Component)]
struct FollowCamera;

#[derive(Resource, Default)]
struct CarMotion {
    velocity: Vec3,
    steering: f32,
    yaw_rate: f32,
    drift_angle: f32,
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.48, 0.65, 0.78)))
        .insert_resource(CarMotion::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "DRIFT ZERO | Touge Prototype".into(),
                resolution: (1440.0_f32, 900.0_f32).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (drive_car, animate_wheels, follow_camera, update_hud))
        .run();
}

fn mat(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    metallic: f32,
    roughness: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        metallic,
        perceptual_roughness: roughness,
        ..default()
    })
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let asphalt = mat(&mut materials, Color::srgb(0.075, 0.085, 0.10), 0.12, 0.88);
    let grass = mat(&mut materials, Color::srgb(0.075, 0.19, 0.105), 0.0, 1.0);
    let concrete = mat(&mut materials, Color::srgb(0.48, 0.51, 0.53), 0.15, 0.72);
    let white = mat(&mut materials, Color::srgb(0.88, 0.89, 0.86), 0.05, 0.4);
    let red = mat(&mut materials, Color::srgb(0.72, 0.045, 0.035), 0.55, 0.26);
    let glass = mat(&mut materials, Color::srgb(0.035, 0.10, 0.14), 0.65, 0.16);
    let rubber = mat(&mut materials, Color::srgb(0.012, 0.014, 0.018), 0.0, 0.92);
    let metal = mat(&mut materials, Color::srgb(0.42, 0.46, 0.49), 0.82, 0.24);
    let tree_mat = mat(&mut materials, Color::srgb(0.035, 0.13, 0.075), 0.0, 1.0);
    let trunk_mat = mat(&mut materials, Color::srgb(0.19, 0.105, 0.055), 0.0, 1.0);

    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(900.0, 900.0)),
        material: grass.clone(),
        ..default()
    });

    // A broad, continuous mountain road made from overlapping curved road sections.
    let path: [(f32, f32, f32); 19] = [
        (0.0, 0.0, 0.0), (0.0, -5.0, 0.0), (1.0, -10.0, 0.0),
        (4.0, -15.0, 0.0), (9.0, -19.0, 0.0), (16.0, -21.0, 0.0),
        (23.0, -20.0, 0.0), (29.0, -16.0, 0.0), (32.0, -10.0, 0.0),
        (31.0, -4.0, 0.0), (26.0, 1.0, 0.0), (19.0, 3.0, 0.0),
        (12.0, 2.0, 0.0), (7.0, 6.0, 0.0), (6.0, 13.0, 0.0),
        (10.0, 19.0, 0.0), (17.0, 22.0, 0.0), (25.0, 21.0, 0.0),
        (31.0, 17.0, 0.0),
    ];
    for i in 0..path.len() - 1 {
        let a = Vec3::new(path[i].0, 0.12, path[i].1);
        let b = Vec3::new(path[i + 1].0, 0.12, path[i + 1].1);
        let delta = b - a;
        let length = delta.length() + 2.0;
        let yaw = delta.x.atan2(-delta.z);
        let center = (a + b) * 0.5;
        commands.spawn(PbrBundle {
            mesh: meshes.add(Cuboid::new(TRACK_WIDTH, 0.24, length)),
            material: asphalt.clone(),
            transform: Transform::from_translation(center)
                .with_rotation(Quat::from_rotation_y(yaw)),
            ..default()
        });

        // Edge lines and guardrails on both sides of each section.
        for side in [-1.0_f32, 1.0] {
            let side_offset = Vec3::new(yaw.cos() * side * (TRACK_WIDTH * 0.5 + 0.7), 0.0,
                                        yaw.sin() * side * (TRACK_WIDTH * 0.5 + 0.7));
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.16, 0.12, length)),
                material: white.clone(),
                transform: Transform::from_translation(center + side_offset + Vec3::Y * 0.14)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                ..default()
            });
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.18, 0.48, length)),
                material: concrete.clone(),
                transform: Transform::from_translation(center + side_offset + Vec3::Y * 0.48)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                ..default()
            });
        }
    }

    // Mountain slopes and stylized pine forest around the road.
    for x in -9_i32..=9 {
        for z in -8..=8 {
            let px = x as f32 * 13.0 + ((z * 7) % 5) as f32 * 1.8;
            let pz = z as f32 * 14.0 + ((x * 3) % 7) as f32 * 1.5;
            if px < 42.0 && px > -24.0 && pz < 31.0 && pz > -25.0 { continue; }
            let h = 4.0 + ((x * 13 + z * 17).abs() % 9) as f32;
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cylinder::new(0.28, 2.2)),
                material: trunk_mat.clone(),
                transform: Transform::from_xyz(px, 1.1, pz),
                ..default()
            });
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cone { radius: 2.4, height: h }),
                material: tree_mat.clone(),
                transform: Transform::from_xyz(px, 1.7 + h * 0.35, pz),
                ..default()
            });
        }
    }

    // Player car: custom low-poly coupe body, cabin, bumpers, lights and four wheels.
    let car_root = commands.spawn((
        SpatialBundle {
            transform: Transform::from_xyz(0.0, 0.85, -3.0),
            ..default()
        },
        PlayerCar,
    )).id();

    let body = meshes.add(Cuboid::new(1.86, 0.48, 4.15));
    let cabin = meshes.add(Cuboid::new(1.52, 0.62, 1.95));
    let bumper = meshes.add(Cuboid::new(1.9, 0.18, 0.22));
    let headlight = meshes.add(Cuboid::new(0.42, 0.12, 0.12));
    let wheel_mesh = meshes.add(Cylinder::new(0.39, 0.24));
    let wheel_positions = [
        Vec3::new(-0.99, -0.12, -1.32), Vec3::new(0.99, -0.12, -1.32),
        Vec3::new(-0.99, -0.12, 1.32), Vec3::new(0.99, -0.12, 1.32),
    ];
    commands.entity(car_root).with_children(|car| {
        car.spawn(PbrBundle {
            mesh: body.clone(), material: red.clone(),
            transform: Transform::from_xyz(0.0, 0.18, 0.0),
            ..default()
        });
        car.spawn(PbrBundle {
            mesh: cabin.clone(), material: glass.clone(),
            transform: Transform::from_xyz(0.0, 0.68, 0.18),
            ..default()
        });
        car.spawn(PbrBundle {
            mesh: bumper.clone(), material: metal.clone(),
            transform: Transform::from_xyz(0.0, -0.02, -2.13),
            ..default()
        });
        car.spawn(PbrBundle {
            mesh: bumper.clone(), material: metal.clone(),
            transform: Transform::from_xyz(0.0, -0.02, 2.13),
            ..default()
        });
        for x in [-0.62, 0.62] {
            car.spawn(PbrBundle {
                mesh: headlight.clone(),
                material: white.clone(),
                transform: Transform::from_xyz(x, 0.22, -2.12),
                ..default()
            });
        }
        for pos in wheel_positions {
            car.spawn((
                PbrBundle {
                    mesh: wheel_mesh.clone(),
                    material: rubber.clone(),
                    transform: Transform::from_translation(pos)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ..default()
                },
                WheelVisual,
            ));
        }
    });

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 18_000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(-80.0, 120.0, 60.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 5.5, 10.0)
                .looking_at(Vec3::new(0.0, 0.5, -2.0), Vec3::Y),
            ..default()
        },
        FollowCamera,
    ));

    commands.spawn(TextBundle::from_section(
        "DRIFT ZERO  |  W/S throttle & brake  |  A/D steer  |  SPACE handbrake  |  R reset",
        TextStyle { font_size: 20.0, color: Color::WHITE, ..default() },
    ).with_style(Style {
        position_type: PositionType::Absolute,
        top: Val::Px(18.0),
        left: Val::Px(22.0),
        ..default()
    }));
}

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion: ResMut<CarMotion>,
    mut query: Query<&mut Transform, With<PlayerCar>>,
) {
    let Ok(mut transform) = query.get_single_mut() else { return; };
    let dt = time.delta_seconds().min(0.04);
    if keys.just_pressed(KeyCode::KeyR) {
        transform.translation = Vec3::new(0.0, 0.85, -3.0);
        transform.rotation = Quat::IDENTITY;
        motion.velocity = Vec3::ZERO;
        motion.yaw_rate = 0.0;
    }

    let throttle = if keys.pressed(KeyCode::KeyW) { 1.0 } else { 0.0 };
    let brake = if keys.pressed(KeyCode::KeyS) { 1.0 } else { 0.0 };
    let handbrake = keys.pressed(KeyCode::Space);
    let steer_input = (keys.pressed(KeyCode::KeyD) as i8 - keys.pressed(KeyCode::KeyA) as i8) as f32;
    motion.steering = motion.steering.lerp(steer_input, (dt * 7.5).clamp(0.0, 1.0));

    let forward = transform.rotation * Vec3::NEG_Z;
    let right = transform.rotation * Vec3::X;
    let forward_speed = motion.velocity.dot(forward);
    let lateral_speed = motion.velocity.dot(right);
    let acceleration = if brake > 0.0 { -brake * 17.0 } else { throttle * 12.0 };
    motion.velocity += forward * acceleration * dt;

    let speed_factor = (forward_speed.abs() / 7.0).clamp(0.0, 1.0);
    let steering_angle = motion.steering * 0.58 * speed_factor;
    let yaw_accel = steering_angle * (forward_speed.signum().max(0.0) + 0.25) * 2.8;
    motion.yaw_rate += yaw_accel * dt;
    motion.yaw_rate *= 1.0 - (dt * if handbrake { 1.7 } else { 3.2 });
    transform.rotate_y(motion.yaw_rate * dt);

    let lateral_grip = if handbrake { 0.65 } else { 4.8 };
    motion.velocity -= right * lateral_speed * (lateral_grip * dt).min(1.0);
    motion.velocity *= 1.0 - (dt * (0.12 + brake * 1.8)).clamp(0.0, 0.95);
    let max_speed = 55.0;
    if motion.velocity.length() > max_speed {
        motion.velocity = motion.velocity.normalize() * max_speed;
    }

    transform.translation += motion.velocity * dt;
    transform.translation.y = 0.85;
    motion.drift_angle = lateral_speed.atan2(forward_speed.abs().max(0.1)).to_degrees();
}

fn animate_wheels(
    time: Res<Time>,
    motion: Res<CarMotion>,
    mut wheels: Query<&mut Transform, With<WheelVisual>>,
) {
    let roll = motion.velocity.length() * time.delta_seconds() / 0.39;
    for mut transform in &mut wheels {
        transform.rotate_local_x(roll);
    }
}

fn follow_camera(
    time: Res<Time>,
    car: Query<&Transform, (With<PlayerCar>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerCar>)>,
) {
    let (Ok(car), Ok(mut camera)) = (car.get_single(), camera.get_single_mut()) else { return; };
    let forward = car.rotation * Vec3::NEG_Z;
    let target = car.translation - forward * 8.5 + Vec3::Y * 4.2;
    camera.translation = camera.translation.lerp(target, (time.delta_seconds() * 4.0).clamp(0.0, 1.0));
    camera.look_at(car.translation + forward * 2.0 + Vec3::Y * 0.6, Vec3::Y);
}

fn update_hud(
    motion: Res<CarMotion>,
    mut text: Query<&mut Text>,
) {
    // The top HUD is intentionally lightweight; driving remains keyboard-first.
    for mut item in &mut text {
        if let Some(section) = item.sections.first_mut() {
            let speed = motion.velocity.length() * 3.6;
            section.value = format!(
                "DRIFT ZERO  |  W/S throttle & brake  |  A/D steer  |  SPACE handbrake  |  R reset     |     {:03.0} km/h   |   drift {:>3.0}°",
                speed, motion.drift_angle
            );
        }
    }
}
