use bevy::{
    dev_tools::fps_overlay::{FpsOverlayPlugin, FpsOverlayConfig},
    prelude::*,
    text::FontSmoothing,
};

mod fluid;
mod ui;

use fluid::{types::N, FluidPlugin};



fn main () {
    App::new()
    .add_plugins((
                DefaultPlugins,
                FpsOverlayPlugin {
                    config: FpsOverlayConfig {
                        text_config: TextFont {
                            // Here we define size of our overlay
                            font_size: 42.0,
                            // If we want, we can use a custom font
                            font: default(),
                            // We could also disable font smoothing,
                            font_smoothing: FontSmoothing::default(),
                        },
                        // We can also change color of the overlay
                        text_color: Color::WHITE,
                        enabled: true,
                    },
                },
            ))
        .add_plugins(FluidPlugin)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Time::<Fixed>::default())
        .add_systems(Startup, startup)
        .add_systems(Update, (ui::movement, ui::update_cursor))
        .run();
}

fn startup(
    mut commands: Commands,
)   {
    commands.spawn((
            Camera2d,
            Transform::from_xyz((8*N/2) as f32, (8*N /2-1) as f32, 0.0)));

    commands.insert_resource(ui::MousePosition::new(Vec3::ZERO, Vec3::ZERO));
}


