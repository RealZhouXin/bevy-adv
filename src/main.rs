use bevy::{log::LogPlugin, prelude::*};

mod player;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::WHITE))
        .add_plugins(DefaultPlugins.set(LogPlugin {
            level: bevy::log::Level::DEBUG,
            filter: "info,bevy_adv=debug,wgpu_hal=warn".to_string(),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_plugins(player::PlayerPlugin)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
