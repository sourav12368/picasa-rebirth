#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod commands;
mod config;
mod edit;
mod effects;
mod files;
mod image_ops;
mod keymap;
mod library;
mod macro_script;
mod metadata;
mod overlay;
mod platform;
mod ui;
mod viewer;

use gpui::{
    point, prelude::*, px, size, App, Bounds, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowOptions,
};
use std::path::PathBuf;

#[derive(Default)]
struct Options {
    screenshot: Option<PathBuf>,
    input: Option<PathBuf>,
    reset: bool,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = std::ffi::OsString>) -> anyhow::Result<Self> {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            if arg == "--screenshot" {
                options.screenshot = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("Missing screenshot path"))?
                        .into(),
                );
            } else if arg == "--reset-config" {
                options.reset = true;
            } else if options.input.is_none() && !arg.to_string_lossy().starts_with('-') {
                options.input = Some(arg.into());
            }
        }
        Ok(options)
    }
}

#[cfg(windows)]
fn send_to_bottom(window: &Window) -> anyhow::Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        },
    };
    if let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window)
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .as_raw()
    {
        // Borrowed only while the GPUI window exists. Never move or focus the capture window.
        unsafe {
            SetWindowPos(
                HWND(handle.hwnd.get() as _),
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            )?;
        }
    }
    Ok(())
}

fn capture(window: &mut Window, path: PathBuf, frames: u8) {
    window.on_next_frame(move |window, cx| {
        if frames > 1 {
            capture(window, path, frames - 1);
        } else {
            if let Err(err) = window
                .render_to_image()
                .and_then(|image| Ok(image.save_with_format(&path, image::ImageFormat::Png)?))
            {
                eprintln!("Could not save {}: {err}", path.display());
                std::process::exit(1);
            }
            cx.quit();
        }
    });
    window.refresh();
}

fn main() -> anyhow::Result<()> {
    let options = Options::parse(std::env::args_os().skip(1))?;
    let config = if options.reset {
        let cfg = config::AppConfig::default();
        cfg.save();
        cfg
    } else {
        config::AppConfig::load()
    };
    let capture_mode = options.screenshot.is_some();
    gpui_platform::application()
        .with_assets(ui::Assets)
        .run(move |cx: &mut App| {
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    platform::clear_macos_topmost_window();
                    cx.quit()
                }
            })
            .detach();
            let [w, h] = if config.remember_size {
                config.window_size.map(|v| v.max(300.))
            } else {
                [1280., 720.]
            };
            let mut bounds = Bounds::centered(None, size(px(w), px(h)), cx);
            if config.remember_position {
                if let Some([x, y]) = config.window_pos {
                    bounds.origin = point(px(x), px(y));
                }
            }
            let full = !capture_mode && overlay::native_start(&config);
            let system = config.border_style == config::BorderStyle::SystemDefault && !full;
            cx.bind_keys(app::bindings());
            let opening = cx.open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("Picasa Rebirth".into()),
                        appears_transparent: !system,
                        traffic_light_position: Some(point(px(16.), px(20.))),
                    }),
                    focus: !capture_mode,
                    window_background: gpui::WindowBackgroundAppearance::Transparent,
                    window_bounds: Some(if full {
                        WindowBounds::Fullscreen(bounds)
                    } else {
                        WindowBounds::Windowed(bounds)
                    }),
                    window_min_size: Some(size(px(120.), px(120.))),
                    window_decorations: Some(if system {
                        WindowDecorations::Server
                    } else {
                        WindowDecorations::Client
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    if let Some(path) = options.screenshot {
                        #[cfg(windows)]
                        if let Err(e) = send_to_bottom(window) {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                        capture(window, path, 115);
                    }
                    cx.new(|cx| app::Photos::new(config, options.input, capture_mode, window, cx))
                },
            );
            cx.spawn(async move |_| {
                if let Err(e) = opening.await {
                    eprintln!("Window failed: {e}");
                    std::process::exit(1);
                }
            })
            .detach();
            if !capture_mode {
                cx.activate(true);
            }
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments_are_independent() {
        let opts = Options::parse(
            ["--reset-config", "a b.jpg", "--screenshot", "result.png"]
                .into_iter()
                .map(Into::into),
        )
        .unwrap();
        assert!(opts.reset);
        assert_eq!(opts.input, Some("a b.jpg".into()));
        assert_eq!(opts.screenshot, Some("result.png".into()));
        assert!(Options::parse(["--screenshot"].into_iter().map(Into::into)).is_err());
    }
}
