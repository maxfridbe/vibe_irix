//! Vibe IRIX: an Indigo Magic-inspired virtual desktop, based on GameBase.
#![deny(clippy::correctness)]
use bevy::prelude::*;
#[allow(unused_imports)]
use bevy_egui::{EguiContexts, EguiPlugin};
#[allow(unused_imports)]
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
/// Renderer-independent native Rust Clay layout module.
pub use clay_layout as clay;
pub mod animation;
pub mod application;
mod apps;
pub mod audio;
pub mod branding;
pub mod chess_game;
mod chrome;
pub mod commands;
pub mod demos;
pub mod file_types;
pub mod fonts;
pub mod fsn;
pub mod icons;
mod image_resources;
pub mod input;
pub mod model;
pub mod network;
pub mod platform;
pub mod preferences;
pub mod saver;
pub mod scripting;
pub mod scroll;
pub mod selection;
pub mod shell;
pub mod showcase;
pub mod sound;
pub mod svg;
pub mod system;
mod vector;
pub mod widgets;
pub mod window_manager;

#[derive(Resource, Default)]
struct DesktopResource(shell::Shell);
#[derive(Resource, Default)]
struct Contacts(input::ContactInput);
// NativeActivity may be recreated in the same process after rotation.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    platform::android::set_activity(Some(app));
    static REPORTER: std::sync::Once = std::sync::Once::new();
    REPORTER.call_once(platform::android::install_panic_reporter);
    run_game();
    platform::android::set_activity(None);
}

#[cfg(not(target_os = "android"))]
#[bevy_main]
fn main() {
    run_game();
}
/// Shared entrypoint retained from GameBase for native, Android and WASM hosts.
pub fn run_game() {
    #[cfg(target_os = "android")]
    {
        platform::gles2_runner::run();
    }
    #[cfg(not(target_os = "android"))]
    {
        let mut app = App::new();
        let plugins = DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Vibe IRIX {} — Indigo Magic", branding::VERSION.trim()),
                resolution: (1280.0_f32, 800.0_f32).into(),
                canvas: Some("#game-canvas".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        });

        app.insert_non_send_resource(AudioThread);
        app.insert_resource(ClearColor(Color::srgb(0.3, 0.43, 0.58)))
            .add_plugins(EmbeddedAssetPlugin {
                mode: PluginMode::ReplaceDefault,
            })
            .add_plugins(plugins)
            .add_plugins(EguiPlugin)
            .init_resource::<DesktopResource>()
            .init_resource::<Contacts>()
            .add_systems(Startup, |mut commands: Commands| {
                commands.spawn(Camera2d);
            })
            .add_systems(
                PreUpdate,
                sync_ui_scale.before(bevy_egui::EguiSet::InitContexts),
            )
            .add_systems(
                PreUpdate,
                prepare_contacts
                    .after(bevy_egui::EguiSet::ProcessInput)
                    .before(bevy_egui::EguiSet::BeginPass),
            )
            .add_systems(Startup, platform::audio::setup)
            .add_systems(Update, (desktop_ui, platform::audio::sync).chain());
        app.run();
    }
}
// CPAL device streams must be serviced and released on the same thread.
struct AudioThread;
fn desktop_ui(
    _thread: NonSend<AudioThread>,
    mut contexts: EguiContexts,
    mut desktop: ResMut<DesktopResource>,
    time: Res<Time>,
) {
    desktop
        .0
        .show_host(contexts.ctx_mut(), time.elapsed_secs_f64());
}

/// Keep input conversion, viewport bounds and GPU transforms at the same scale.
fn sync_ui_scale(desktop: Res<DesktopResource>, mut settings: Query<&mut bevy_egui::EguiSettings>) {
    for mut setting in &mut settings {
        setting.scale_factor = desktop.0.desktop.ui_scale;
    }
}

fn prepare_contacts(
    mut contacts: ResMut<Contacts>,
    mut desktop: ResMut<DesktopResource>,
    mut contexts: Query<(&mut bevy_egui::EguiInput, &mut bevy_egui::EguiContext)>,
) {
    for (mut raw, mut ctx) in &mut contexts {
        raw.0.events.extend(desktop.0.take_osk_events());
        contacts
            .0
            .prepare(&mut raw.0, ctx.get_mut(), desktop.0.desktop.large_controls);
    }
}

pub mod window_policy;

pub mod terminal;
