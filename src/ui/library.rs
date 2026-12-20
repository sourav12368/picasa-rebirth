use super::{
    controls::{handle_menu_key, place_menu, render_menu_overlay, MenuKeyOutcome, MenuRow},
    theme::Theme,
};
use crate::app::{AddFolder, CloseMenu, Help, Menu, Notes, Open, OpenSettings, Photos};
use crate::config::ThemeMode;
use gpui::{
    anchored, deferred, div, img, point, prelude::*, px, svg, Anchor, AnyElement, Context, Div,
    ExternalPaths, FontWeight, MouseButton, Rgba, Stateful, Window, WindowControlArea,
};
use gpui::{ImageSource, KeyDownEvent, MouseDownEvent, MouseMoveEvent, ObjectFit, ScrollEvent};
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum LibraryMenuAction {
    Open,
    AddFolder,
    ThemeMode(ThemeMode),
    Strip,
    Pin,
    Ghost,
    Pass,
    Border,
    Corners,
    Full,
    Settings,
    Shortcuts,
    Macros,
    ConfigEditor,
    Help,
    About,
    Minimize,
    Zoom,
}

fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
pub(super) fn icon(name: &'static str, edge: f32, color: Rgba) -> impl IntoElement {
    svg()
        .path(name)
        .size(px(edge))
        .flex_none()
        .text_color(color)
}
fn button(id: &'static str, t: Theme) -> Stateful<Div> {
    button_hover(id, t.hover)
}
fn button_hover(id: &'static str, hover: Rgba) -> Stateful<Div> {
    row()
        .id(id)
        .justify_center()
        .rounded(px(7.))
        .cursor_pointer()
        .h(px(32.))
        .flex_none()
        .px(px(10.))
        .gap(px(7.))
        .hover(move |s| s.bg(hover))
}

pub(super) fn caption(name: &'static str, area: WindowControlArea, t: Theme) -> impl IntoElement {
    row()
        .id(name)
        .justify_center()
        .w(px(if cfg!(windows) { 46. } else { 28. }))
        .h(px(32.))
        .window_control_area(area)
        .hover(move |s| {
            if name == "x" {
                s.bg(Theme::close_hover()).text_color(Theme::on_accent())
            } else {
                s.bg(t.hover)
            }
        })
        .on_click(move |_, w, _| {
            if !cfg!(windows) {
                match area {
                    WindowControlArea::Min => w.minimize_window(),
                    WindowControlArea::Max => w.zoom_window(),
                    WindowControlArea::Close => w.remove_window(),
                    _ => {}
                }
            }
        })
        .child(icon(name, 14., t.label))
}

struct HeldPhoto(PathBuf);
struct DragPhoto;
impl Render for DragPhoto {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .bg(Theme::accent())
            .p(px(8.))
            .rounded(px(8.))
            .child(icon("image", 22., Theme::on_accent()))
    }
}
impl Photos {
    fn sidebar_row(&self, starred: bool, t: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let active = starred == self.starred && self.library.focused_folder.is_none();
        let name = match (starred, active) {
            (true, true) => "star-fill",
            (true, false) => "star",
            (false, true) => "images-fill",
            _ => "images",
        };
        let label = if starred { "Starred" } else { "All photos" };
        row()
            .id(label)
            .px(px(10.))
            .gap(px(9.))
            .h(px(28.))
            .rounded(px(6.))
            .cursor_pointer()
            .when(active, |d| d.bg(t.tint).font_weight(FontWeight::SEMIBOLD))
            .when(!active, |d| d.hover(move |s| s.bg(t.hover)))
            .child(icon(
                name,
                16.,
                if active { t.accent_text } else { t.secondary },
            ))
            .child(label)
            .child(div().flex_1())
            .child(
                div().text_size(px(12.)).text_color(t.secondary).child(
                    if starred {
                        self.config.stars.len()
                    } else {
                        self.library.total
                    }
                    .to_string(),
                ),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.starred = starred;
                s.library.filter(&s.config, starred);
                s.library.drawer = false;
                s.menu = None;
                cx.notify()
            }))
    }

    fn welcome(
        &self,
        t: Theme,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let compact = width < 260. || height < 180.;
        let small = width < 470. || height < 276.;
        let status = self
            .message
            .clone()
            .or_else(|| {
                self.input.as_ref().map(|p| {
                    p.file_name()
                        .unwrap_or(p.as_os_str())
                        .to_string_lossy()
                        .into_owned()
                })
            })
            .unwrap_or_else(|| {
                if self.starred {
                    "Star photos to see them here".into()
                } else {
                    "Drop an image or folder here".into()
                }
            });
        let open = button_hover("open", Theme::accent_hover())
            .px(px(14.))
            .bg(Theme::accent())
            .text_color(Theme::on_accent())
            .child(icon("image", 16., Theme::on_accent()))
            .child("Open Image")
            .on_click(cx.listener(|s, _, _, cx| s.choose(false, cx)));
        let folder = button("folder", t)
            .px(px(14.))
            .bg(t.raised)
            .border_1()
            .border_color(t.separator)
            .child(icon("folder-open", 16., t.secondary))
            .child("Add Folder")
            .on_click(cx.listener(|s, _, _, cx| s.choose(true, cx)));
        let shortcuts = button("help", t)
            .text_color(t.accent_text)
            .child("Shortcuts  F1")
            .on_click(cx.listener(move |s, _, _, cx| {
                s.menu = Some(Menu::Help);
                cx.notify()
            }));
        let notes = button("notes", t)
            .text_color(t.accent_text)
            .child("About & Notes")
            .on_click(cx.listener(move |s, _, _, cx| {
                s.menu = Some(Menu::Notes);
                cx.notify()
            }));
        column()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(
                column()
                    .items_center()
                    .gap(px(if small { 8. } else { 10. }))
                    .w(px(width.min(470.)))
                    .child(
                        row()
                            .gap(px(14.))
                            .when(width < 200., |d| d.flex_col().gap(px(4.)))
                            .child(img("mark.png").size(px(if compact { 28. } else { 56. })))
                            .child(
                                column()
                                    .child(
                                        div()
                                            .text_size(px(if compact { 14. } else { 25. }))
                                            .line_height(px(if compact { 18. } else { 31. }))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Picasa Rebirth"),
                                    )
                                    .when(!compact, |d| {
                                        d.child(
                                            div()
                                                .text_size(px(13.))
                                                .text_color(t.secondary)
                                                .child("Community edition"),
                                        )
                                    }),
                            ),
                    )
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .text_size(px(16.))
                                .truncate()
                                .max_w_full()
                                .child(status),
                        )
                        .child(
                            row()
                                .gap(px(10.))
                                .when(width < 300., |d| d.flex_col())
                                .child(open)
                                .child(folder),
                        )
                    })
                    .when(!small, |d| {
                        d.child(
                            row()
                                .text_size(px(12.))
                                .gap(px(4.))
                                .child(shortcuts)
                                .child(notes)
                                .child(
                                    div()
                                        .id("welcome-ghost")
                                        .ml(px(8.))
                                        .px(px(8.))
                                        .py(px(2.))
                                        .rounded(px(6.))
                                        .cursor_pointer()
                                        .when(self.config.overlay_opacity < 0.99, |d| {
                                            d.bg(t.tint).text_color(t.accent_text)
                                        })
                                        .when(self.config.overlay_opacity >= 0.99, |d| {
                                            d.text_color(t.secondary)
                                        })
                                        .hover(move |s| s.bg(t.hover))
                                        .child(if self.config.overlay_opacity < 0.99 {
                                            format!(
                                                "Ghost {:.0}%",
                                                self.config.overlay_opacity * 100.
                                            )
                                        } else {
                                            "Ghost 58%".into()
                                        })
                                        .on_click(cx.listener(|s, _, w, cx| {
                                            s.overlay_action(crate::overlay::Op::Ghost, w, cx)
                                        })),
                                ),
                        )
                        .child(
                            div().text_size(px(12.)).text_color(t.secondary).child(
                                if cfg!(target_os = "macos") {
                                    "⌘O to open  ·  Right-click for tools"
                                } else {
                                    "Ctrl+O to open  ·  Right-click for tools"
                                },
                            ),
                        )
                    }),
            )
    }

    fn library_menu_rows(&self, width: f32, is_full: bool) -> Vec<MenuRow<LibraryMenuAction>> {
        use LibraryMenuAction::*;
        let c = &self.config;
        let view_items = vec![
            MenuRow::item(
                "Light theme",
                None,
                c.theme_mode() == crate::config::ThemeMode::Light,
                ThemeMode(crate::config::ThemeMode::Light),
            ),
            MenuRow::item(
                "Dark theme",
                None,
                c.theme_mode() == crate::config::ThemeMode::Dark,
                ThemeMode(crate::config::ThemeMode::Dark),
            ),
            MenuRow::item(
                "Mixed theme",
                None,
                c.theme_mode() == crate::config::ThemeMode::Mixed,
                ThemeMode(crate::config::ThemeMode::Mixed),
            ),
            MenuRow::Separator,
            MenuRow::item(
                format!("Border: {}", c.border_style.label()),
                Some("F12"),
                false,
                Border,
            ),
            MenuRow::item("Rounded corners", None, c.corner_radius > 0, Corners),
            MenuRow::item("Fullscreen", Some("F11"), is_full, Full),
        ];
        let overlay_items = vec![
            MenuRow::item("Always on top", Some("F4"), c.always_on_top, Pin),
            MenuRow::item(
                if c.overlay_opacity < 0.99 {
                    format!("Ghost overlay ({:.0}%)", c.overlay_opacity * 100.)
                } else {
                    "Ghost overlay 58%".into()
                },
                Some("Alt+G"),
                c.overlay_opacity < 0.99,
                Ghost,
            ),
            MenuRow::item("Hand over control", Some("\\"), self.overlay.passthrough, Pass),
        ];
        let tools_items = vec![
            MenuRow::item("Settings…", Some("Ctrl+,"), false, Settings),
            MenuRow::item("Shortcuts…", Some("Ctrl+K"), false, Shortcuts),
            MenuRow::item("Macros…", Some("Ctrl+M"), false, Macros),
            MenuRow::item("Config editor…", Some("Ctrl+T"), false, ConfigEditor),
            MenuRow::Separator,
            MenuRow::item("Help", Some("F1"), false, Help),
            MenuRow::item("About", Some("Ctrl+F1"), false, About),
        ];
        let mut rows = vec![
            MenuRow::item("Open Image…", Some("Ctrl+O"), false, Open),
            MenuRow::item("Add Folder…", Some("Ctrl+Shift+O"), false, AddFolder),
            MenuRow::Separator,
            MenuRow::item("Show filmstrip", Some("Ctrl+2"), c.show_thumbnails, Strip),
            MenuRow::submenu("View", view_items),
            MenuRow::submenu("Overlay", overlay_items),
            MenuRow::submenu("Tools", tools_items),
        ];
        if width < 180. {
            rows.push(MenuRow::Separator);
            rows.push(MenuRow::item("Minimize", None, false, Minimize));
            rows.push(MenuRow::item("Zoom", None, false, Zoom));
        }
        rows
    }

    fn run_library_menu_action(
        &mut self,
        act: LibraryMenuAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use LibraryMenuAction::*;
        self.close_lib_menu();
        match act {
            Open => self.choose(false, cx),
            AddFolder => self.choose(true, cx),
            ThemeMode(mode) => self.overlay_action(crate::overlay::Op::Theme(mode), w, cx),
            Strip => {
                self.config.show_thumbnails = !self.config.show_thumbnails;
                self.config.save();
                cx.notify();
            }
            Pin => self.overlay_action(crate::overlay::Op::Pin, w, cx),
            Ghost => self.overlay_action(crate::overlay::Op::Ghost, w, cx),
            Pass => self.overlay_action(crate::overlay::Op::Pass, w, cx),
            Border => self.overlay_action(crate::overlay::Op::Border, w, cx),
            Corners => self.overlay_action(crate::overlay::Op::CornerRadius, w, cx),
            Full => self.overlay_action(crate::overlay::Op::Full, w, cx),
            Settings => self.open_settings(crate::ui::settings::TAB_GENERAL, cx),
            Shortcuts => self.open_settings(crate::ui::settings::TAB_SHORTCUTS, cx),
            Macros => {
                self.settings.macro_open = true;
                cx.notify();
            }
            ConfigEditor => {
                self.settings.config_draft = self.config.to_editor_text();
                self.open_settings(crate::ui::settings::TAB_ADVANCED, cx);
            }
            Help => {
                self.menu = Some(Menu::Help);
                cx.notify();
            }
            About => {
                self.menu = Some(Menu::Notes);
                cx.notify();
            }
            Minimize => w.minimize_window(),
            Zoom => w.zoom_window(),
        }
    }

    fn popup(
        &self,
        menu: Menu,
        t: Theme,
        width: f32,
        height: f32,
        is_full: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if menu == Menu::More {
            let rows = self.library_menu_rows(width, is_full);
            let menu_w = (width - 16.).clamp(140., 240.);
            let pointer = self
                .menu_pos
                .map(|p| point(f32::from(p.x), f32::from(p.y)))
                .unwrap_or_else(|| point(width - menu_w - 8., 48.));
            let ent_act = cx.entity();
            let ent_ht = cx.entity();
            let ent_hs = cx.entity();
            let ent_os = cx.entity();
            let ent_dis = cx.entity();
            return render_menu_overlay(
                "lib-menu",
                rows,
                pointer,
                point(width, height),
                self.menu_index,
                self.submenu_open,
                self.submenu_index,
                t,
                move |act, w, cx| {
                    ent_act.update(cx, |s, cx| s.run_library_menu_action(act, w, cx));
                },
                move |idx, is_sub, _, cx| {
                    ent_ht.update(cx, |s, cx| {
                        let changed = s.menu_index != Some(idx)
                            || (is_sub && s.submenu_open != Some(idx))
                            || (!is_sub && s.submenu_open.is_some());
                        s.menu_index = Some(idx);
                        if is_sub {
                            if s.submenu_open != Some(idx) {
                                s.submenu_open = Some(idx);
                                s.submenu_index = None;
                            }
                        } else {
                            s.submenu_open = None;
                            s.submenu_index = None;
                        }
                        if changed {
                            cx.notify();
                        }
                    });
                },
                move |idx, _, cx| {
                    ent_hs.update(cx, |s, cx| {
                        if s.submenu_index != Some(idx) {
                            s.submenu_index = Some(idx);
                            cx.notify();
                        }
                    });
                },
                move |idx, _, cx| {
                    ent_os.update(cx, |s, cx| {
                        s.menu_index = Some(idx);
                        s.submenu_open = Some(idx);
                        s.submenu_index = Some(0);
                        cx.notify();
                    });
                },
                move |_, cx| {
                    ent_dis.update(cx, |s, cx| {
                        s.close_lib_menu();
                        cx.notify();
                    });
                },
            )
            .into_any_element();
        }
        let menu_w = (width - 16.).clamp(120., 260.);
        let pointer = self
            .menu_pos
            .map(|p| point(f32::from(p.x), f32::from(p.y)))
            .unwrap_or_else(|| point(width - menu_w - 8., 48.));
        let origin = place_menu(pointer, point(menu_w, 140.), point(width, height), 8.);
        let mut popup = column()
            .id("popup")
            .max_h(px((height - 16.).max(60.)))
            .overflow_y_scroll()
            .when(width < 180., |d| d.text_size(px(12.)))
            .w(px(menu_w))
            .p(px(6.))
            .gap(px(2.))
            .rounded(px(10.))
            .bg(t.raised)
            .border_1()
            .border_color(t.separator)
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                s.close_lib_menu();
                cx.notify();
            }));
        match menu {
            Menu::More => unreachable!(),
            Menu::Help => {
                popup = popup
                    .child(div().p(px(10.)).child(if cfg!(target_os = "macos") {
                        "⌘O   Open Image\n⇧⌘O   Add Folder\nF1   Shortcuts"
                    } else {
                        "Ctrl+O   Open Image\nCtrl+Shift+O   Add Folder\nF1   Shortcuts"
                    }))
                    .child(
                        button("dismiss", t)
                            .text_color(t.accent_text)
                            .child("Done")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.close_lib_menu();
                                cx.notify()
                            })),
                    );
            }
            Menu::Notes => {
                popup = popup
                    .child(div().p(px(10.)).child(
                        "Picasa Rebirth\nCommunity edition\n\nAn independent tribute to Picasa.",
                    ))
                    .child(
                        button("dismiss", t)
                            .text_color(t.accent_text)
                            .child("Done")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.close_lib_menu();
                                cx.notify()
                            })),
                    );
            }
        }
        deferred(
            anchored()
                .position(point(px(origin.x), px(origin.y)))
                .anchor(Anchor::TopLeft)
                .snap_to_window_with_margin(px(8.))
                .child(popup),
        )
        .priority(2)
        .into_any_element()
    }
}

impl Photos {
    pub(super) fn scene(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.viewer.release(window);
        if self.viewer.active {
            return self.viewer_screen(window, cx).into_any_element();
        }
        let t = Theme::new(self.effective_dark(window));
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        self.library.release(window);
        let wide = width >= 960. && height >= 620.;
        let sidebar = if wide {
            self.sidebar
        } else {
            self.library.drawer
        };
        if self.library.rail == 0. {
            self.library.rail = 240.
        }
        let rail_width = self.library.rail.min(width - 40.);
        let loaded = self.library.total > 0;
        let left = if sidebar { rail_width } else { 0. };
        let tray = height >= 350. && width >= 390.;
        let label = if self.starred {
            "Starred"
        } else {
            "All photos"
        };
        let drag = row()
            .id("drag")
            .window_control_area(WindowControlArea::Drag)
            .h_full()
            .flex_1()
            .on_mouse_down(MouseButton::Left, |e, w, _| {
                if !cfg!(windows) {
                    if e.click_count == 2 {
                        w.titlebar_double_click()
                    } else {
                        w.start_window_move()
                    }
                }
            })
            .when(width >= 500., |d| {
                d.child(
                    column()
                        .ml(px(16.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                        .child(
                            div()
                                .text_color(t.secondary)
                                .text_size(px(12.))
                                .child(format!("{} photos", self.library.count)),
                        ),
                )
            });
        let header = row()
            .w_full()
            .h(px(52.))
            .flex_none()
            .border_b_1()
            .border_color(t.separator)
            .when(width >= 360. || cfg!(target_os = "macos"), |d| {
                d.child(
                    row()
                        .h_full()
                        .w(px(if sidebar { rail_width } else { 94. }))
                        .justify_end()
                        .when(sidebar, |d| {
                            d.bg(t.sidebar).border_r_1().border_color(t.separator)
                        })
                        .when(width >= 360., |d| {
                            d.child(
                                button("sidebar", t)
                                    .mr(px(8.))
                                    .child(icon("sidebar-simple", 18., t.secondary))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if wide {
                                            s.sidebar = !s.sidebar
                                        } else {
                                            s.library.drawer = !s.library.drawer
                                        }
                                        cx.notify()
                                    })),
                            )
                        }),
                )
            })
            .child(drag)
            .when(loaded && width - left > 610., |d| {
                d.child(self.tools(t, width - left, cx))
            })
            .when(width > 400., |d| {
                d.child(
                    button("theme", t)
                        .child(icon(
                            if self.config.dark_mode { "sun" } else { "moon" },
                            18.,
                            t.secondary,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| s.toggle_theme(cx))),
                )
            })
            .child(
                button("more", t)
                    .mr(px(6.))
                    .child(icon("dots-three", 20., t.label))
                    .on_click(cx.listener(move |s, e: &gpui::ClickEvent, _, cx| {
                        if s.menu.is_some() {
                            s.close_lib_menu();
                        } else {
                            s.menu = Some(Menu::More);
                            s.menu_pos = Some(e.position());
                            s.menu_index = Some(0);
                            s.submenu_open = None;
                            s.submenu_index = None;
                        }
                        cx.notify()
                    })),
            )
            .when(!cfg!(target_os = "macos") && !window.is_fullscreen() && !self.overlay.system, |d| {
                d.child(
                    row()
                        .h_full()
                        .items_start()
                        .when(width >= 180., |d| {
                            d.child(caption("minus", WindowControlArea::Min, t))
                                .child(caption(
                                    if window.is_maximized() {
                                        "copy-simple"
                                    } else {
                                        "square"
                                    },
                                    WindowControlArea::Max,
                                    t,
                                ))
                        })
                        .child(caption("x", WindowControlArea::Close, t)),
                )
            });
        let rail = column()
            .w(px(left))
            .h_full()
            .flex_none()
            .px(px(8.))
            .pt(px(14.))
            .gap(px(2.))
            .bg(t.sidebar)
            .border_r_1()
            .border_color(t.separator)
            .child(
                div()
                    .ml(px(10.))
                    .h(px(24.))
                    .text_color(t.secondary)
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Library"),
            )
            .child(self.sidebar_row(false, t, cx))
            .child(self.sidebar_row(true, t, cx))
            .child(self.tree(t, cx))
            .when(loaded, |d| {
                d.child(
                    button("side-add", t)
                        .mb(px(12.))
                        .child(icon("plus", 16., t.secondary))
                        .child("Add Folder")
                        .on_click(cx.listener(|s, _, _, cx| s.choose(true, cx))),
                )
            })
            .child(
                div()
                    .absolute()
                    .right_0()
                    .top_0()
                    .h_full()
                    .w(px(6.))
                    .cursor_col_resize()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, _, _| s.library.resizing = true),
                    ),
            );
        let mut body = column().flex_1().h_full().min_w_0();
        let tray_height = if !tray {
            0.
        } else if self.library.tray.is_empty() || self.library.collapsed {
            56.
        } else {
            100.
        };
        if self.library.scanning {
            body = body.child(row().flex_1().justify_center().child("Looking for photos…"))
        } else if loaded {
            let mut h = height - 52. - tray_height;
            if let Some(err) = self.library.error.clone() {
                h -= 32.;
                body = body.child(
                    button("retry", t)
                        .child(format!("{err} · Retry"))
                        .on_click(cx.listener(|s, _, _, cx| s.import(vec![], cx))),
                )
            }
            if width - left <= 610. && width - left >= 260. {
                h -= 32.;
                body = body.child(self.tools(t, width - left, cx))
            }
            body = body.child(self.grid(t, width - left, h, cx));
        } else {
            body = body.child(self.welcome(t, width - left, height - 52. - tray_height, cx))
        }
        if tray {
            body = body.child(self.photo_tray(t, cx))
        }
        column()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(t.content)
            .font_family(Theme::font())
            .text_color(t.label)
            .text_size(px(14.))
            .line_height(px(20.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|s, e, w, cx| s.library_key(e, w, cx)))
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if s.library.resizing && e.dragging() {
                    s.library.rail = f32::from(e.position.x).clamp(200., 320.);
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, _| {
                    if s.library.slider {
                        s.config.save();
                    }
                    s.library.slider = false;
                    s.library.resizing = false;
                }),
            )
            .on_action(cx.listener(|s, _: &Open, _, cx| s.choose(false, cx)))
            .on_action(cx.listener(|s, _: &AddFolder, _, cx| s.choose(true, cx)))
            .on_action(cx.listener(|s, _: &OpenSettings, _, cx| {
                s.open_settings(crate::ui::settings::TAB_GENERAL, cx)
            }))
            .on_action(cx.listener(|s, _: &Help, _, cx| {
                s.menu = Some(Menu::Help);
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &Notes, _, cx| {
                s.menu = Some(Menu::Notes);
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &CloseMenu, _, cx| {
                s.close_lib_menu();
                if !s.library.query.is_empty() {
                    s.library.query.clear();
                    s.library.filter(&s.config, s.starred)
                } else {
                    s.library.searching = false
                }
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.menu = Some(Menu::More);
                    s.menu_pos = Some(e.position);
                    s.menu_index = Some(0);
                    s.submenu_open = None;
                    s.submenu_index = None;
                    cx.stop_propagation();
                    cx.notify()
                }),
            )
            .on_drop(cx.listener(|s, paths: &ExternalPaths, _, cx| {
                s.import(paths.paths().to_vec(), cx);
                s.message = None;
                cx.notify()
            }))
            .child(header)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .when(sidebar, |d| d.child(rail))
                    .child(body),
            )
            .when_some(self.menu, |d, menu| {
                let is_full = self.overlay.full || window.is_fullscreen();
                d.child(self.popup(menu, t, width, height, is_full, cx))
            })
            .into_any_element()
    }
}

impl Photos {
    fn tree(&self, t: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tree = column().id("tree").flex_1().overflow_y_scroll().mt(px(10.));
        let mut year = 0;
        for (i, g) in self.library.folders.iter().enumerate() {
            let y = g.date.year();
            let closed = self.library.closed.contains(&y);
            if year != y {
                year = y;
                tree = tree.child(
                    row()
                        .id(("year", i))
                        .flex_none()
                        .h(px(24.))
                        .px(px(10.))
                        .justify_between()
                        .mt(px(8.))
                        .text_color(t.secondary)
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .child(y.to_string())
                        .child(icon(
                            if closed { "caret-right" } else { "caret-down" },
                            12.,
                            t.secondary,
                        ))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if !s.library.closed.remove(&y) {
                                s.library.closed.insert(y);
                            }
                            cx.notify()
                        })),
                );
            }
            if closed {
                continue;
            }
            tree = tree.child(
                row()
                    .id(("folder", i))
                    .flex_none()
                    .px(px(10.))
                    .h(px(28.))
                    .gap(px(9.))
                    .rounded(px(6.))
                    .hover(move |d| d.bg(t.hover))
                    .cursor_pointer()
                    .when(self.library.focused_folder == Some(i), |d| d.bg(t.tint))
                    .child(icon("folder-open", 16., t.secondary))
                    .child(
                        div().flex_1().truncate().child(
                            g.path
                                .file_name()
                                .unwrap_or(g.path.as_os_str())
                                .to_string_lossy()
                                .into_owned(),
                        ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.secondary)
                            .child(g.files.len().to_string()),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let l = &mut s.library;
                        s.starred = false;
                        l.query.clear();
                        l.filter(&s.config, false);
                        l.layout(l.columns.max(1), l.pitch, 0.);
                        l.scroll = l.visible[i].top;
                        l.focused_folder = Some(i);
                        l.drawer = false;
                        cx.notify()
                    })),
            );
        }
        tree
    }
    fn tools(&self, t: Theme, room: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let fraction = (self.config.library_edge.clamp(80, 320) - 80) as f32 / 240.;
        let slider = row()
            .id("size")
            .w(px(120.))
            .h(px(28.))
            .relative()
            .cursor_pointer()
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .bg(t.separator)
                    .rounded_full()
                    .child(
                        div()
                            .w(px(120. * fraction))
                            .h_full()
                            .bg(Theme::accent())
                            .rounded_full(),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(106. * fraction))
                    .size(px(14.))
                    .rounded_full()
                    .bg(Theme::on_accent())
                    .border_1()
                    .border_color(t.separator)
                    .shadow_sm(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.library.slider = true;
                    s.config.library_edge = (80.
                        + (f32::from(e.position.x) - s.library.slider_left) * 2.)
                        .clamp(80., 320.) as u16;
                    cx.notify()
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if s.library.slider && e.dragging() {
                    let x = f32::from(e.position.x) - s.library.slider_left;
                    s.config.library_edge = (80. + x * 2.).clamp(80., 320.) as u16;
                    cx.notify()
                }
            }))
            .child(
                gpui::canvas(|_, _, _| (), {
                    let entity = cx.entity();
                    move |bounds, _, _, cx| {
                        entity.update(cx, |s, _| s.library.slider_left = f32::from(bounds.left()))
                    }
                })
                .absolute()
                .inset_0(),
            );
        let l = &self.library;
        let text = if l.searching {
            format!("{}│", l.query)
        } else if l.query.is_empty() {
            "Search".into()
        } else {
            l.query.clone()
        };
        row()
            .gap(px(6.))
            .flex_none()
            .when(room > 830., |d| {
                d.child(icon("image", 14., t.secondary))
                    .child(slider)
                    .child(icon("image", 18., t.secondary))
            })
            .when(room > 680. || room < 610., |d| {
                d.child(
                    button("list", t)
                        .child(icon(
                            if l.list { "squares-four" } else { "rows" },
                            17.,
                            t.secondary,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.library.list = !s.library.list;
                            cx.notify()
                        })),
                )
                .child(
                    button("sort", t)
                        .child(icon("arrows-down-up", 17., t.secondary))
                        .when(l.reverse, |b| b.bg(t.tint))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.library.reverse = !s.library.reverse;
                            s.library.filter(&s.config, s.starred);
                            cx.notify()
                        })),
                )
            })
            .child(
                button("search", t)
                    .w(px(if l.searching && room > 960. {
                        260.
                    } else {
                        180.
                    }))
                    .bg(t.sidebar)
                    .border_1()
                    .border_color(if l.searching {
                        Theme::accent()
                    } else {
                        t.separator
                    })
                    .child(icon("magnifying-glass", 16., t.secondary))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_color(t.secondary)
                            .child(text),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.library.searching = true;
                        cx.notify()
                    })),
            )
    }
    fn library_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.menu == Some(Menu::More) {
            let width = f32::from(w.viewport_size().width);
            let is_full = self.overlay.full || w.is_fullscreen();
            let rows = self.library_menu_rows(width, is_full);
            match handle_menu_key(
                e.keystroke.key.as_str(),
                &rows,
                &mut self.menu_index,
                &mut self.submenu_open,
                &mut self.submenu_index,
            ) {
                MenuKeyOutcome::Updated => {
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                MenuKeyOutcome::Close => {
                    self.close_lib_menu();
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                MenuKeyOutcome::Trigger(act) => {
                    self.run_library_menu_action(act, w, cx);
                    cx.stop_propagation();
                    return;
                }
                MenuKeyOutcome::Ignored => {}
            }
        }
        if !e.is_held && !self.library.searching {
            let key = crate::keymap::KeyCombo::from_gpui(&e.keystroke);
            if key.ctrl && key.key == "Num2" {
                self.config.show_thumbnails = !self.config.show_thumbnails;
                self.config.save();
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if let Some(op) = crate::overlay::Op::key(&key) {
                self.overlay_action(op, w, cx);
                cx.stop_propagation();
                return;
            }
        }
        if !e.is_held
            && !self.library.searching
            && (e.keystroke.modifiers.control || e.keystroke.modifiers.platform)
            && e.keystroke.key == "v"
        {
            self.file_action(crate::files::Action::Paste, cx);
            return;
        }
        if !e.is_held && !self.library.searching && !self.library.selected.is_empty() {
            let key = crate::keymap::KeyCombo::from_gpui(&e.keystroke);
            if let Some(a) = crate::files::Action::key(&key) {
                if a.library() {
                    self.file_action(a, cx);
                    return;
                }
            }
        }
        let k = &e.keystroke;
        let key = k.key.as_str();
        let cmd = k.modifiers.control || k.modifiers.platform;
        let l = &mut self.library;
        if !l.searching && key == "enter" && l.count > 0 {
            let i = l.cursor.unwrap_or(0);
            self.open_index(i, cx);
            return;
        }
        if cmd && key == "f" {
            l.searching = true
        } else if l.searching {
            match key {
                "backspace" => {
                    l.query.pop();
                }
                "enter" => l.searching = false,
                _ if !cmd => {
                    if let Some(c) = &k.key_char {
                        l.query.push_str(c)
                    } else if key == "space" {
                        l.query.push(' ')
                    } else {
                        return;
                    }
                }
                _ => return,
            }
            l.filter(&self.config, self.starred)
        } else if key == "-" || key == "=" || key == "+" {
            self.config.library_edge = (self.config.library_edge as i32
                + if key == "-" { -8 } else { 8 })
            .clamp(80, 320) as u16;
            self.config.save()
        } else if l.count == 0 {
            return;
        } else if cmd && key == "a" {
            l.anchor = Some(0);
            l.select(l.count - 1, true, false)
        } else if key == "space" {
            if let Some(i) = l.cursor {
                let path = l.file(i).clone();
                self.star(path, cx);
                return;
            }
        } else if key == "h" {
            l.hold(l.selected.clone())
        } else {
            let cols = l.columns as isize;
            let delta = match key {
                "left" => -1,
                "right" => 1,
                "up" => -cols,
                "down" => cols,
                _ => return,
            };
            let i = l
                .cursor
                .map(|n| n.saturating_add_signed(delta))
                .unwrap_or(0)
                .min(l.count - 1);
            l.select(i, k.modifiers.shift, cmd);
            let g = &l.visible[l.visible.partition_point(|g| g.start <= i) - 1];
            let y = g.top + ((i - g.start) / l.columns) as f32 * l.pitch;
            if y < l.scroll || y + 44. + l.pitch > l.scroll + l.viewport {
                l.scroll = y
            }
        }
        cx.stop_propagation();
        cx.notify()
    }
    pub(super) fn thumbnail(
        &mut self,
        p: &PathBuf,
        t: Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut cell = div()
            .size_full()
            .bg(t.sidebar)
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(6.));
        if let Some(&id) = self.library.by_path.get(p) {
            match self.library.thumb(id, p, cx) {
                Ok(Some(image)) => {
                    cell = cell.child(
                        img(ImageSource::Render(image))
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    )
                }
                Err(()) => {
                    cell = cell.child(button("retry-thumb", t).child("Retry").on_click(
                        cx.listener(move |s, _, _, cx| {
                            s.library.retry(id);
                            cx.notify()
                        }),
                    ))
                }
                _ => (),
            }
        }
        cell
    }
    fn grid(
        &mut self,
        t: Theme,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let list = self.library.list;
        let cols = if list {
            1
        } else {
            (((width - 28.) / (self.config.library_edge.clamp(80, 320) as f32 + 4.)).floor()
                as usize)
                .max(1)
        };
        let pitch = if list {
            60.
        } else {
            ((width - 28.) / cols as f32).max(44.)
        };
        self.library.layout(cols, pitch, height);
        self.library.viewport = height;
        let mut body = column()
            .id("grid")
            .relative()
            .overflow_hidden()
            .flex_1()
            .min_h_0()
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                s.library.scroll = (s.library.scroll - f32::from(e.delta.pixel_delta(px(40.)).y))
                    .clamp(0., s.library.height);
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.library.searching = false;
                    s.menu = None;
                    cx.notify()
                }),
            );
        if self.library.count == 0 {
            return body
                .justify_center()
                .items_center()
                .child(if self.starred {
                    "No starred photos"
                } else {
                    "No matches"
                })
                .child(
                    button("clear-filter", t)
                        .child("Show all photos")
                        .text_color(t.accent_text)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.starred = false;
                            s.library.query.clear();
                            s.library.filter(&s.config, false);
                            cx.notify()
                        })),
                );
        }
        let mut headers = Vec::new();
        let first = self.library.first_section();
        for j in first..self.library.visible.len() {
            let g = &self.library.visible[j];
            let top = g.top - self.library.scroll;
            if top > height {
                break;
            }
            let n = g.ids.len();
            let start = g.start;
            let f = &self.library.folders[g.folder];
            let name = f
                .path
                .file_name()
                .unwrap_or(f.path.as_os_str())
                .to_string_lossy()
                .into_owned();
            let hh = if top < 0. { 36. } else { 44. };
            let end = top + 44. + (n.div_ceil(cols) as f32) * pitch;
            headers.push(
                row()
                    .id(("section", j))
                    .absolute()
                    .top(px(top.max(0.).min(end - hh)))
                    .w_full()
                    .px(px(16.))
                    .h(px(hh))
                    .bg(t.content)
                    .gap(px(12.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(name),
                    )
                    .when(width > 390., |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .text_color(t.secondary)
                                .child(format!(
                                    "{} {} {}   ·   {} photos",
                                    f.date.day(),
                                    f.date.month(),
                                    f.date.year(),
                                    n
                                )),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        button("all", t)
                            .text_color(t.accent_text)
                            .child("Select all")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.library.anchor = Some(start);
                                s.library.select(start + n - 1, true, false);
                                cx.notify()
                            })),
                    ),
            );
            let first_row = ((-top - 44.) / pitch).floor().max(0.) as usize;
            for i in start + first_row * cols..start + n {
                let y = top + 44. + ((i - start) / cols) as f32 * pitch;
                if y >= height {
                    break;
                }
                let p = self.library.file(i).clone();
                let selected = self.library.selected.contains(&p);
                let starred = self.config.stars.contains(&p);
                let held = self.library.tray.contains(&p);
                let edge = pitch - 4.;
                let star_path = p.clone();
                let cell = row()
                    .id(("thumb", i))
                    .group("thumb")
                    .on_drag(HeldPhoto(p.clone()), |_, _, _, cx| cx.new(|_| DragPhoto))
                    .absolute()
                    .left(px(16. + ((i - start) % cols) as f32 * pitch))
                    .top(px(y))
                    .h(px(edge))
                    .w(px(if list { width - 32. } else { edge }))
                    .gap(px(10.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .overflow_hidden()
                    .hover(move |s| s.bg(t.tint))
                    .when(selected, |d| d.border_3().border_color(Theme::accent()))
                    .child(
                        div()
                            .size(px(edge))
                            .flex_none()
                            .child(self.thumbnail(&p, t, cx)),
                    )
                    .when(list, |d| {
                        d.child(
                            p.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned(),
                        )
                    })
                    .when(selected || held, |d| {
                        d.child(
                            row()
                                .absolute()
                                .left(px(5.))
                                .top(px(5.))
                                .rounded_full()
                                .bg(Theme::accent())
                                .text_color(Theme::on_accent())
                                .when(selected, |d| {
                                    d.child(icon("check-circle", 20., Theme::on_accent()))
                                })
                                .when(held, |d| d.child("●")),
                        )
                    })
                    .on_click(cx.listener(move |s, e: &gpui::ClickEvent, _, cx| {
                        let m = e.modifiers();
                        s.library.select(i, m.shift, m.control || m.platform);
                        s.input = Some(p.clone());
                        if e.click_count() == 2 {
                            s.open_index(i, cx)
                        }
                        cx.notify()
                    }))
                    .child(
                        row()
                            .id("rate")
                            .when(
                                !starred && !selected && self.library.cursor != Some(i),
                                |d| d.opacity(0.).group_hover("thumb", |s| s.opacity(1.)),
                            )
                            .absolute()
                            .top(px(4.))
                            .right(px(4.))
                            .justify_center()
                            .size(px(24.))
                            .rounded_full()
                            .bg(t.raised)
                            .child(icon(
                                if starred { "star-fill" } else { "star" },
                                16.,
                                if starred { Theme::star() } else { t.secondary },
                            ))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                cx.stop_propagation();
                                s.star(star_path.clone(), cx)
                            })),
                    );
                body = body.child(cell);
            }
        }
        body.children(headers)
    }
    fn photo_tray(&mut self, t: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.library.tray.len();
        let expanded = n > 0 && !self.library.collapsed;
        let mut tray = row()
            .id("tray")
            .on_drop(cx.listener(|s, held: &HeldPhoto, _, cx| {
                let paths = if s.library.selected.contains(&held.0) {
                    s.library.selected.clone()
                } else {
                    vec![held.0.clone()]
                };
                s.library.hold(paths);
                cx.notify()
            }))
            .drag_over::<HeldPhoto>(move |d, _, _, _| d.bg(t.tint).border_color(Theme::accent()))
            .h(px(if expanded { 88. } else { 44. }))
            .flex_none()
            .mx(px(12.))
            .mb(px(12.))
            .px(px(12.))
            .gap(px(6.))
            .rounded(px(if expanded { 14. } else { 22. }))
            .border_1()
            .border_color(t.separator)
            .bg(t.raised)
            .justify_center()
            .text_color(t.secondary)
            .text_size(px(13.))
            .child(
                button("expand", t)
                    .child(icon("tray", 17., t.secondary))
                    .when(n > 0, |d| d.child(n.to_string()))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.library.collapsed = !s.library.collapsed;
                        cx.notify()
                    })),
            );
        if expanded {
            let max = n.saturating_sub(1);
            self.library.tray_first = self.library.tray_first.min(max);
            let mut items = row()
                .id("held")
                .gap(px(6.))
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .on_scroll(cx.listener(move |s, e: &ScrollEvent, _, cx| {
                    let delta = e.delta.pixel_delta(px(36.));
                    let direction = if delta.x + delta.y < px(0.) { 1 } else { -1 };
                    s.library.tray_first = s
                        .library
                        .tray_first
                        .saturating_add_signed(direction)
                        .min(max);
                    cx.notify()
                }));
            for i in self.library.tray_first..(self.library.tray_first + 36).min(n) {
                let p = self.library.tray[i].clone();
                items = items.child(
                    div()
                        .id(("held", i))
                        .size(px(56.))
                        .flex_none()
                        .relative()
                        .child(self.thumbnail(&p, t, cx))
                        .child(
                            row()
                                .id("remove")
                                .absolute()
                                .right_0()
                                .top_0()
                                .bg(t.raised)
                                .rounded_full()
                                .size(px(18.))
                                .justify_center()
                                .cursor_pointer()
                                .child(icon("x", 12., t.label))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.library.tray.remove(i);
                                    cx.notify()
                                })),
                        ),
                );
            }
            tray =
                tray.child(items)
                    .child(button("clear", t).child("Clear").on_click(cx.listener(
                        |s, _, _, cx| {
                            s.library.tray.clear();
                            s.library.tray_first = 0;
                            cx.notify()
                        },
                    )))
        }
        if n > 0 {
            tray =
                tray.child(button("tray-actions", t).child("Actions…").on_click(
                    cx.listener(|s, _, _, cx| s.file_action(crate::files::Action::Tray, cx)),
                ))
        }
        if !self.library.selected.is_empty() {
            tray = tray.child(
                button("hold", t)
                    .text_color(t.accent_text)
                    .child(format!(
                        "Hold {} in Photo Tray",
                        self.library.selected.len()
                    ))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.library.hold(s.library.selected.clone());
                        cx.notify()
                    })),
            )
        } else if n == 0 {
            tray = tray.child("Drop photos here to hold a selection")
        }
        tray
    }
}
