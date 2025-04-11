use bevy::{input::ButtonInput, math::Vec3, prelude::*, render::camera::Camera};

#[derive(Resource)]
pub struct MousePosition {
    pub cur: Vec3,
    pub vel: Vec3,
}

impl MousePosition {
    pub fn new(cur: Vec3, vel: Vec3) -> Self {
        MousePosition {
            cur,
            vel,
        }
    }
}

pub fn update_cursor(
    mut cursor: ResMut<MousePosition>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
    windows: Query<&Window>,
)   {
    let (camera, camera_transform) = *camera_query;

    let Ok(window) = windows.get_single() else { return; };

    let Some(cursor_position) = window.cursor_position() else { return; };

    let Ok(point) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    let prev = cursor.cur.clone();

    cursor.cur = point.origin;

    cursor.vel = cursor.cur - prev;
}



#[allow(dead_code)]
pub fn movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &mut OrthographicProjection), With<Camera>>,
)   {
    for (mut transform, mut ortho) in query.iter_mut() {
        let mut direction = Vec3::ZERO;

        if keyboard_input.pressed(KeyCode::KeyA) {
            direction -= Vec3::new(1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            direction += Vec3::new(1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::KeyW) {
            direction += Vec3::new(0.0, 1.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::KeyS) {
            direction -= Vec3::new(0.0, 1.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::KeyZ) {
            ortho.scale += 0.1;
        }
        if keyboard_input.pressed(KeyCode::KeyX) {
            ortho.scale -= 0.1;
        }

        if ortho.scale < 0.5 {
            ortho.scale = 0.5;
        }

        let z = transform.translation.z;
        transform.translation += time.delta_secs() * direction * 500.;

        transform.translation.z = z;
    }
}
