mod bridge;
mod engine;
mod spells;

use bevy::{
    asset::AssetMetaCheck,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    post_process::bloom::Bloom,
    prelude::*,
    window::{Window, WindowPlugin, WindowResolution},
};
use engine::{shapes::init_assets, MainCamera, PracticeState};

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.035, 0.014, 0.048)),
            ..default()
        },
        Tonemapping::AcesFitted,
        Bloom::NATURAL,
        DebandDither::Enabled,
    ));
}

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Grimoire — Touhou Spell Card Practice".into(),
                        canvas: Some("#bevy".into()),
                        resolution: WindowResolution::new(480, 640),
                        resizable: false,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .init_resource::<PracticeState>()
        .add_systems(Startup, (setup_camera, init_assets, engine::spawn_scene_entities).chain())
        .add_systems(
            Update,
            (
                engine::handle_commands_and_hotkeys,
                engine::reset_spell_if_needed,
                engine::sync_visuals_and_bridge,
            )
                .chain(),
        )
        .add_systems(
            FixedUpdate,
            (
                engine::fixed_simulation_step,
                engine::update_lasers_and_familiars,
            )
                .chain(),
        )
        .run();
}
