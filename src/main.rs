// Release builds on Windows are GUI-subsystem apps, so no console window opens alongside the viewer.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod config;
mod effects;
mod image_ops;
mod keymap;
mod macro_script;
mod metadata;
mod platform;
mod ui;

use app::OnePhotoViewerApp;
use config::{AppConfig, BorderStyle};
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut screenshot_path: Option<PathBuf> = None;
    let mut initial_input: Option<PathBuf> = None;
    let mut reset_cfg = false;

    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            if let Some(p) = args.next() {
                screenshot_path = Some(PathBuf::from(p));
            }
        } else if arg == "--reset-config" {
            reset_cfg = true;
        } else if initial_input.is_none() && !arg.starts_with('-') {
            initial_input = Some(PathBuf::from(arg));
        }
    }

    let config = if reset_cfg {
        let c = AppConfig::default();
        c.save();
        c
    } else {
        AppConfig::load()
    };

    let init_size = if config.remember_size {
        [
            config.window_size[0].max(300.0),
            config.window_size[1].max(300.0),
        ]
    } else {
        [1280.0, 720.0]
    };

    let start_native_fs = config.remember_fullscreen
        && config.was_fullscreen
        && !config.always_on_top
        && config.background != config::BackgroundMode::Transparent
        && config.overlay_opacity >= 0.99;

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Picasa Rebirth")
        .with_inner_size(init_size)
        .with_min_inner_size([120.0, 120.0])
        .with_transparent(true)
        .with_decorations(config.border_style == BorderStyle::SystemDefault && !start_native_fs)
        .with_window_level(if config.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        })
        .with_fullscreen(start_native_fs);

    if config.remember_position {
        if let Some([x, y]) = config.window_pos {
            viewport = viewport.with_position([x, y]);
        }
    }

    let is_screenshot = screenshot_path.is_some();
    if is_screenshot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let mut native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let start_accessory = config.always_on_top && !start_native_fs && !is_screenshot;
    #[cfg(target_os = "macos")]
    {
        if is_screenshot || start_accessory {
            native_options.event_loop_builder = Some(Box::new(move |builder| {
                use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
                if is_screenshot {
                    builder.with_activate_ignoring_other_apps(false);
                }
                if start_accessory {
                    builder.with_activation_policy(ActivationPolicy::Accessory);
                }
            }));
        }
    }

    eframe::run_native(
        "Picasa Rebirth",
        native_options,
        Box::new(move |cc| {
            install_system_ui_fonts(&cc.egui_ctx);
            Ok(Box::new(OnePhotoViewerApp::new(
                config,
                initial_input,
                screenshot_path,
            )))
        }),
    )
}

fn install_system_ui_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let prop_candidates: &[&str] = &[
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFCompact.ttf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ];
    for p in prop_candidates {
        if let Ok(bytes) = std::fs::read(p) {
            fonts
                .font_data
                .insert("tvos_ui".to_owned(), egui::FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.insert(0, "tvos_ui".to_owned());
            }
            break;
        }
    }
    let mono_candidates: &[&str] = &[
        "/System/Library/Fonts/SFNSMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
    ];
    for p in mono_candidates {
        if let Ok(bytes) = std::fs::read(p) {
            fonts
                .font_data
                .insert("tvos_mono".to_owned(), egui::FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.insert(0, "tvos_mono".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}
