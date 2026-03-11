use bevy::prelude::*;
use rand::Rng;

#[derive(Component)]
struct Paddle;
#[derive(Component)]
struct Ball;
#[derive(Component)]
struct Brick;

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;
const PADDLE_WIDTH: f32 = 120.0;
const PADDLE_HEIGHT: f32 = 20.0;
const PADDLE_SPEED: f32 = 500.0;
const BALL_SIZE: f32 = 20.0;
const BALL_SPEED_X: f32 = 300.0;
const BALL_SPEED_Y: f32 = 250.0;
const BRICK_WIDTH: f32 = 100.0;
const BRICK_HEIGHT: f32 = 30.0;
const HALF_WINDOW_WIDTH: f32 = WINDOW_WIDTH / 2.0;
const HALF_PADDLE_WIDTH: f32 = PADDLE_WIDTH / 2.0;
const HALF_WINDOW_HEIGHT: f32 = WINDOW_HEIGHT / 2.0;
const BRICK_GAP: f32 = 20.0;
const BRICK_COUNT: i32 = 5;
const BRICK_ROWS: i32 = 3;

fn startup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite {
            color: Color::WHITE,
            custom_size: Some(Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(0.0, -300.0, 0.0),
        Paddle,
    ));

    commands.spawn((
        Sprite {
            color: Color::WHITE,
            custom_size: Some(Vec2::new(BALL_SIZE, BALL_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, -260.0, 0.0),
        Velocity {
            x: BALL_SPEED_X,
            y: BALL_SPEED_Y,
        },
        Ball,
    ));

    for row in 0..BRICK_ROWS {
        let y = 250.0 - row as f32 * (BRICK_HEIGHT + BRICK_GAP);

        for i in 0..BRICK_COUNT {
            let x = -240.0 + i as f32 * (BRICK_WIDTH + BRICK_GAP);

            commands.spawn((
                Sprite {
                    color: Color::WHITE,
                    custom_size: Some(Vec2::new(BRICK_WIDTH, BRICK_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(x, y, 0.0),
                Brick,
            ));
        }
    }
}
fn move_paddle(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Paddle>>,
    time: Res<Time>,
) {
    for mut transform in &mut query {
        if keyboard_input.pressed(KeyCode::KeyA) {
            transform.translation.x -= PADDLE_SPEED * time.delta_secs();
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            transform.translation.x += PADDLE_SPEED * time.delta_secs();
        }
        if transform.translation.x < -HALF_WINDOW_WIDTH + HALF_PADDLE_WIDTH {
            transform.translation.x = -HALF_WINDOW_WIDTH + HALF_PADDLE_WIDTH;
        }
        if transform.translation.x > HALF_WINDOW_WIDTH - HALF_PADDLE_WIDTH {
            transform.translation.x = HALF_WINDOW_WIDTH - HALF_PADDLE_WIDTH;
        }
    }
}
fn move_ball(mut query: Query<(&mut Transform, &mut Velocity), With<Ball>>, time: Res<Time>) {
    for (mut transform, mut velocity) in &mut query {
        transform.translation.x += velocity.x * time.delta_secs();
        transform.translation.y += velocity.y * time.delta_secs();

        if transform.translation.x >= HALF_WINDOW_WIDTH - BALL_SIZE / 2.0 {
            velocity.x = -velocity.x;
        }
        if transform.translation.x <= -HALF_WINDOW_WIDTH + BALL_SIZE / 2.0 {
            velocity.x = -velocity.x;
        }
        if transform.translation.y >= HALF_WINDOW_HEIGHT - BALL_SIZE / 2.0 {
            velocity.y = -velocity.y;
        }
    }
}
fn collide(a_pos: Vec3, a_size: Vec2, b_pos: Vec3, b_size: Vec2) -> bool {
    let x_distance = (a_pos.x - b_pos.x).abs();
    let y_distance = (a_pos.y - b_pos.y).abs();
    let x_collision = x_distance < (a_size.x / 2.0) + (b_size.x / 2.0);
    let y_collision = y_distance < (a_size.y / 2.0) + (b_size.y / 2.0);

    x_collision && y_collision
}
fn ball_paddle_collision(
    mut ball_query: Query<(&Transform, &mut Velocity), With<Ball>>,
    paddle_query: Query<&Transform, With<Paddle>>,
) {
    for (ball_transform, mut velocity) in &mut ball_query {
        if velocity.y < 0.0 {
            for paddle_transform in &paddle_query {
                if collide(
                    ball_transform.translation,
                    Vec2::new(BALL_SIZE, BALL_SIZE),
                    paddle_transform.translation,
                    Vec2::new(PADDLE_WIDTH, PADDLE_HEIGHT),
                ) {
                    velocity.y = -velocity.y;
                }
            }
        }
    }
}
fn ball_brick_collision(
    mut commands: Commands,
    mut ball_query: Query<(&Transform, &mut Velocity), With<Ball>>,
    brick_query: Query<(Entity, &Transform), With<Brick>>,
) {
    for (ball_transform, mut velocity) in &mut ball_query {
        for (brick_entity, brick_transform) in &brick_query {
            if collide(
                ball_transform.translation,
                Vec2::new(BALL_SIZE, BALL_SIZE),
                brick_transform.translation,
                Vec2::new(BRICK_WIDTH, BRICK_HEIGHT),
            ) {
                velocity.y = -velocity.y;
                commands.entity(brick_entity).despawn();
            }
        }
    }
}
fn reset_ball_if_missed(mut query: Query<(&mut Transform, &mut Velocity), With<Ball>>) {
    let mut rng = rand::thread_rng();
    let random_x = rng.gen_range(-350.0..350.0);
    for (mut transform, mut velocity) in &mut query {
        if transform.translation.y < -HALF_WINDOW_HEIGHT {
            transform.translation = Vec3::new(0.0, -260.0, 0.0);
            velocity.x = random_x;
            velocity.y = BALL_SPEED_Y;
        }
    }
}
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Breakout".into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, startup)
        .add_systems(
            Update,
            (
                move_paddle,
                move_ball,
                ball_paddle_collision,
                ball_brick_collision,
                reset_ball_if_missed,
            ),
        )
        .run();
}
