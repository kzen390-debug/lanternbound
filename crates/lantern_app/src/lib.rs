pub mod game;
pub mod shaders;

use bevy::prelude::*;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::window::{WindowMode, WindowPlugin};

use crate::game::LanternGamePlugin;
use crate::shaders::LanternShaderPlugin;

#[cfg_attr(target_os = "android", bevy_main)]
pub fn main() {
    run_game();
}

pub fn run_game() {
    let mut app = App::new();

    #[cfg(target_os = "android")]
    let window_mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
    #[cfg(not(target_os = "android"))]
    let window_mode = WindowMode::Windowed;

    app.insert_resource(ClearColor(Color::srgb(0.07, 0.09, 0.15)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Lanternbound".to_string(),
                        mode: window_mode,
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings {
                        backends: Some(Backends::VULKAN | Backends::GL),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((LanternShaderPlugin, LanternGamePlugin))
        .run();
}
