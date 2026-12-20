use super::theme::Theme;
use crate::app::{AddFolder, CloseMenu, Help, Menu, Notes, Open, Photos};
use gpui::{
    div, img, prelude::*, px, svg, Context, Div, ExternalPaths, FontWeight, MouseButton, Rgba,
    Stateful, Window, WindowControlArea,
};

fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
fn icon(name: &'static str, edge: f32, color: Rgba) -> impl IntoElement {
    svg()
        .path(name)
        .size(px(edge))
        .flex_none()
        .text_color(color)
}
fn button(id: &'static str, t: Theme) -> Stateful<Div> {
    row()
        .id(id)
        .justify_center()
        .rounded(px(7.))
        .cursor_pointer()
        .h(px(32.))
        .flex_none()
        .px(px(10.))
        .gap(px(7.))
        .hover(move |s| s.bg(t.hover))
}

fn caption(name: &'static str, area: WindowControlArea, t: Theme) -> impl IntoElement {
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

impl Photos {
    fn sidebar_row(&self, starred: bool, t: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let active = starred == self.starred;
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
            .child(div().text_size(px(12.)).text_color(t.secondary).child("0"))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.starred = starred;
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
        let open = button("open", t)
            .px(px(14.))
            .bg(Theme::accent())
            .text_color(Theme::on_accent())
            .hover(|s| s.bg(Theme::accent_hover()))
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
            .on_click(cx.listener(|s, _, _, cx| {
                s.menu = Some(Menu::Help);
                cx.notify()
            }));
        let notes = button("notes", t)
            .text_color(t.accent_text)
            .child("About & Notes")
            .on_click(cx.listener(|s, _, _, cx| {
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
                                .child(div().ml(px(8.)).text_color(t.secondary).child("Ghost 58%")),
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

    fn popup(
        &self,
        menu: Menu,
        t: Theme,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut popup = column()
            .id("popup")
            .max_h(px(height - 54.))
            .overflow_y_scroll()
            .when(width < 180., |d| d.text_size(px(12.)))
            .absolute()
            .top(px(48.))
            .right(px(6.))
            .w(px((width - 12.).min(260.)))
            .p(px(6.))
            .rounded(px(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.separator)
            .shadow_lg();
        match menu {
            Menu::More => {
                popup = popup
                    .child(
                        button("menu-open", t)
                            .child("Open Image")
                            .on_click(cx.listener(|s, _, _, cx| s.choose(false, cx))),
                    )
                    .child(
                        button("menu-add", t)
                            .child("Add Folder")
                            .on_click(cx.listener(|s, _, _, cx| s.choose(true, cx))),
                    )
                    .child(
                        button("menu-theme", t)
                            .child(if self.config.dark_mode {
                                "Light theme"
                            } else {
                                "Dark theme"
                            })
                            .on_click(cx.listener(|s, _, _, cx| s.toggle_theme(cx))),
                    );
                if width < 180. {
                    popup = popup
                        .child(
                            button("menu-min", t)
                                .child("Minimize")
                                .on_click(|_, w, _| w.minimize_window()),
                        )
                        .child(
                            button("menu-max", t)
                                .child("Zoom")
                                .on_click(|_, w, _| w.zoom_window()),
                        );
                }
            }
            Menu::Help => {
                popup = popup.child(div().p(px(10.)).child(if cfg!(target_os = "macos") {
                    "⌘O   Open Image\n⇧⌘O   Add Folder\nF1   Shortcuts"
                } else {
                    "Ctrl+O   Open Image\nCtrl+Shift+O   Add Folder\nF1   Shortcuts"
                }));
            }
            Menu::Notes => {
                popup = popup.child(div().p(px(10.)).child(
                    "Picasa Rebirth\nCommunity edition\n\nAn independent tribute to Picasa.",
                ));
            }
        }
        popup.child(
            button("dismiss", t)
                .text_color(t.accent_text)
                .child("Done")
                .on_click(cx.listener(|s, _, _, cx| {
                    s.menu = None;
                    cx.notify()
                })),
        )
    }
}

impl Render for Photos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(self.config.dark_mode);
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        let sidebar = self.sidebar && width >= 960.;
        let left = if sidebar { 240. } else { 0. };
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
                                .child("0 photos"),
                        ),
                )
            });
        let header = row()
            .w_full()
            .h(px(52.))
            .flex_none()
            .border_b_1()
            .border_color(t.separator)
            .when(width >= 960. || cfg!(target_os = "macos"), |d| {
                d.child(
                    row()
                        .h_full()
                        .w(px(if sidebar { 240. } else { 94. }))
                        .justify_end()
                        .when(sidebar, |d| {
                            d.bg(t.sidebar).border_r_1().border_color(t.separator)
                        })
                        .when(width >= 960., |d| {
                            d.child(
                                button("sidebar", t)
                                    .mr(px(8.))
                                    .child(icon("sidebar-simple", 18., t.secondary))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.sidebar = !s.sidebar;
                                        cx.notify()
                                    })),
                            )
                        }),
                )
            })
            .child(drag)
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
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.menu = if s.menu.is_some() {
                            None
                        } else {
                            Some(Menu::More)
                        };
                        cx.notify()
                    })),
            )
            .when(!cfg!(target_os = "macos") && !window.is_fullscreen(), |d| {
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
            .child(self.sidebar_row(true, t, cx));
        let body = column()
            .flex_1()
            .h_full()
            .min_w_0()
            .child(self.welcome(t, width - left, height - if tray { 120. } else { 52. }, cx))
            .when(tray, |d| {
                d.child(
                    row()
                        .h(px(44.))
                        .flex_none()
                        .mx(px(12.))
                        .mb(px(12.))
                        .gap(px(9.))
                        .rounded_full()
                        .border_1()
                        .border_color(t.separator)
                        .bg(t.raised)
                        .justify_center()
                        .text_color(t.secondary)
                        .text_size(px(13.))
                        .child(icon("tray", 17., t.secondary))
                        .child("Drop photos here to hold a selection"),
                )
            });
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
            .on_action(cx.listener(|s, _: &Open, _, cx| s.choose(false, cx)))
            .on_action(cx.listener(|s, _: &AddFolder, _, cx| s.choose(true, cx)))
            .on_action(cx.listener(|s, _: &Help, _, cx| {
                s.menu = Some(Menu::Help);
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &Notes, _, cx| {
                s.menu = Some(Menu::Notes);
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &CloseMenu, _, cx| {
                s.menu = None;
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, _, _, cx| {
                    s.menu = Some(Menu::More);
                    cx.notify()
                }),
            )
            .on_drop(cx.listener(|s, paths: &ExternalPaths, _, cx| {
                s.input = paths.paths().first().cloned();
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
                d.child(self.popup(menu, t, width, height, cx))
            })
    }
}
