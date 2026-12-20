use super::theme::Theme;
use crate::{
    app::{CloseMenu, Photos},
    files::Action::{self, *},
    keymap::KeyCombo,
};
use gpui::{prelude::*, *};
fn row() -> Div {
    div().flex().items_center().gap(px(8.)).flex_none()
}
fn column() -> Div {
    div().flex().flex_col().gap(px(8.))
}
fn button(
    label: impl Into<SharedString>,
    primary: bool,
    cx: &Context<Photos>,
    f: impl Fn(&mut Photos, &mut Context<Photos>) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    row()
        .id(label.clone())
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .justify_center()
        .cursor_pointer()
        .bg(if primary {
            rgba(0x1976d2ff)
        } else {
            rgba(0xffffff16)
        })
        .hover(|s| s.bg(Theme::accent_hover()))
        .child(label)
        .on_click(cx.listener(move |s, _, _, cx| {
            f(s, cx);
            cx.notify()
        }))
}
impl Render for Photos {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_overlay(w, cx);
        let scene = self.scene(w, cx).into_any_element();
        let mut root = div().relative().size_full().child(scene);
        let full = self.overlay.full || w.is_fullscreen();
        let bar_shown = if self.viewer.active {
            let idle = self
                .viewer
                .last_action
                .map_or(0., |t| t.elapsed().as_secs_f32());
            let idle_vis = self.edit.open
                || self.screenshot
                || idle < 2.5
                || self.viewer.menu
                || self.viewer.hover
                || self.overlay.popover
                || self.viewer.error.is_some();
            crate::overlay::bar_shown(&self.config, full, self.overlay.top_hover, idle_vis)
        } else {
            true
        };
        if crate::overlay::border_visible(&self.config, full, bar_shown) {
            let bw = crate::overlay::border_width_for(&self.config);
            let col = crate::overlay::border_color_for(&self.config);
            let radius = self.config.corner_radius as f32;
            root = root
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .border(px(bw))
                        .border_color(col)
                        .rounded(px(radius)),
                )
                .child(
                    div()
                        .absolute()
                        .inset(px(bw))
                        .border_1()
                        .border_color(rgba(0xffffff22))
                        .rounded(px((radius - bw).max(0.))),
                );
        }
        if self.overlay.passthrough {
            root = root.child(
                row()
                    .absolute()
                    .bottom(px(8.))
                    .w_full()
                    .justify_center()
                    .child(
                        div()
                            .max_w(px(320.))
                            .rounded_full()
                            .px_3()
                            .py_1()
                            .bg(rgba(0x1c1c1ef0))
                            .border_1()
                            .border_color(rgba(0x64b5f680))
                            .text_color(rgb(0xffffff))
                            .text_size(px(12.))
                            .child("Press \\ to take control"),
                    ),
            );
        }
        let has_modal = self.tools.dialog.is_some() || self.settings.has_modal();
        if has_modal {
            if !self.dialog_focus.is_focused(w) {
                w.focus(&self.dialog_focus, cx)
            }
            if let Some(a) = self.tools.dialog {
                root = root.child(self.sheet(a, w, cx));
            } else {
                let dark = self.effective_dark(w);
                let t = Theme::new(dark);
                let sz = w.viewport_size();
                if self.settings.macro_open {
                    root = root.child(
                        div()
                            .absolute()
                            .inset_0()
                            .track_focus(&self.dialog_focus)
                            .child(self.render_macro_sheet(t, sz, cx)),
                    );
                } else if self.settings.help_open || self.settings.about_open {
                    root = root.child(
                        div()
                            .absolute()
                            .inset_0()
                            .track_focus(&self.dialog_focus)
                            .child(self.render_help_about_sheet(self.settings.about_open, t, sz, cx)),
                    );
                } else if self.settings.overlay_open {
                    let pw = (f32::from(sz.width) - 24.).clamp(280., 560.);
                    let ph = (f32::from(sz.height) - 24.).clamp(280., 640.);
                    let panel = self.render_settings_panel(t, dark, pw, ph, true, cx);
                    root = root.child(
                        div()
                            .absolute()
                            .inset_0()
                            .occlude()
                            .track_focus(&self.dialog_focus)
                            .flex()
                            .justify_center()
                            .items_center()
                            .bg(rgba(0x00000080))
                            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                                if s.handle_settings_key(e, w, cx) {
                                    cx.stop_propagation();
                                    cx.notify();
                                }
                            }))
                            .child(panel),
                    );
                }
            }
        } else if self.dialog_focus.is_focused(w) {
            w.focus(&self.focus, cx)
        }
        if let Some(msg) = self.tools.toast.clone() {
            root = root.child(
                row()
                    .absolute()
                    .bottom(px(88.))
                    .w_full()
                    .justify_center()
                    .child(
                        div()
                            .max_w(px(480.))
                            .rounded_lg()
                            .px_4()
                            .py_2()
                            .bg(rgb(0x323232))
                            .text_color(rgb(0xffffff))
                            .text_sm()
                            .child(msg),
                    ),
            )
        }
        root
    }
}
impl Photos {
    fn dismiss_sheet(&mut self, cx: &mut Context<Self>) {
        if self.tools.dialog != Some(Busy) {
            self.close_tools();
            cx.notify()
        }
    }
    fn file_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let k = KeyCombo::from_gpui(&e.keystroke);
        if k.key == "Escape" || self.tools.dialog == Some(Exif) && k.ctrl && k.key == "I" {
            self.dismiss_sheet(cx);
            return;
        }
        if self.tools.dialog == Some(Exif) && k.shift && k.key == "I" {
            self.file_action(Map, cx);
            return;
        }
        if !e.is_held && k.key == "Enter" && self.tools.dialog == Some(Rename) {
            self.apply_files(cx);
            return;
        }
        let t = &mut self.tools;
        if t.dialog != Some(Rename) && t.field.is_none() {
            return;
        }
        if k.ctrl && k.key == "A" {
            t.select_all = true;
            cx.notify();
            return;
        }
        if k.key == "Backspace" || k.key == "Delete" {
            if t.select_all {
                t.name.clear()
            } else {
                t.name.pop();
            }
        } else if !k.ctrl && !k.alt {
            if let Some(ch) = &e.keystroke.key_char {
                if ch.chars().any(char::is_control)
                    || t.field.is_some() && !ch.chars().all(|c| c.is_ascii_digit())
                {
                    return;
                }
                if t.select_all {
                    t.name.clear()
                }
                if t.name.len() < 255 {
                    t.name.push_str(ch)
                }
            } else {
                return;
            }
        } else {
            return;
        }
        t.select_all = false;
        if let Some(i) = t.field {
            let n = t.name.parse::<u32>().unwrap_or(0);
            let s = &mut t.settings;
            match i {
                0 => s.delay = n.clamp(20, 5000),
                1 => s.width = n.clamp(1, 16384),
                2 => s.height = n.clamp(1, 16384),
                3 => s.margin = n.min(50),
                _ => s.scale = n.clamp(10, 200),
            }
            if i >= 3 {
                self.preview_page()
            }
        }
        cx.notify()
    }
    fn numeric(&self, label: &'static str, i: usize, v: u32, cx: &Context<Self>) -> Div {
        let value = if self.tools.field == Some(i) {
            format!("{}▏", self.tools.name)
        } else {
            v.to_string()
        };
        row().justify_between().child(label).child(
            button(value, self.tools.field == Some(i), cx, move |s, _| {
                s.tools.field = Some(i);
                s.tools.name = v.to_string();
                s.tools.select_all = true
            })
            .id(("field", i))
            .w(px(100.)),
        )
    }
    fn sheet(&self, a: Action, w: &Window, cx: &Context<Self>) -> impl IntoElement {
        let t = &self.tools;
        let s = t.settings;
        let size = w.viewport_size();
        let heading = match a {
            Rename => "Rename photo",
            Delete(true) => "Delete permanently?",
            Delete(false) => "Move to Trash?",
            Exif => "Photo information",
            Print | DirectPrint => "Print preview",
            Gif => "Make an animated GIF",
            Tray => "Photo Tray",
            Busy => "Working…",
            _ => "Files and tools",
        };
        let mut body = column().id("dialog-body").overflow_y_scroll().min_h_0();
        let mut footer = row().flex_wrap().justify_end();
        let name = t
            .paths
            .first()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let count = t.paths.len();
        let action = |label: &'static str, cmd: Action| {
            button(label, false, cx, move |s, cx| s.file_action(cmd, cx))
        };
        let mut submit = None;
        match a {
            Tray | Menu => {
                let entries = if a == Tray {
                    vec![
                        ("Play slideshow", Slide),
                        ("Export PNG copies…", Export),
                        ("Rotate left & export…", Rotate(false)),
                        ("Rotate right & export…", Rotate(true)),
                        ("Print first photo…", Print),
                        ("Make GIF…", Gif),
                        ("Copy first photo", Copy),
                        ("Rename first photo…", Rename),
                        ("Move to Trash…", Delete(false)),
                    ]
                } else {
                    let mut list = vec![
                        ("Save    Ctrl+S", Save),
                        ("Save as…    Ctrl+Alt+S", SaveAs),
                        ("Copy    Ctrl+C", Copy),
                        ("Cut    Ctrl+X", Cut),
                        ("Paste    Ctrl+V", Paste),
                        ("Show in folder    Ctrl+F", Reveal),
                        ("Open with…    Ctrl+E", External),
                        ("Set as wallpaper    Ctrl+B", Wallpaper),
                        ("Rename…    F2", Rename),
                        ("Print…    Ctrl+P", Print),
                        ("EXIF…    Ctrl+I", Exif),
                        ("Show on map    Shift+I", Map),
                        ("Make GIF…    Ctrl+G", Gif),
                        ("Move to Trash    Delete", Delete(false)),
                    ];
                    if self.edit.selection.is_some() {
                        list.insert(2, ("Save selection…", Selection))
                    }
                    list
                };
                body = body.child(if a == Tray {
                    format!("{count} held")
                } else {
                    name
                });
                for pair in entries.chunks(2) {
                    body = body.child(
                        row()
                            .flex_wrap()
                            .children(pair.iter().map(|&(label, cmd)| action(label, cmd).flex_1())),
                    )
                }
            }
            Exif => {
                for (i, (key, val)) in t.meta.entries.iter().enumerate() {
                    body = body.child(
                        row()
                            .when(i % 2 == 1, |d| d.bg(rgba(0xffffff08)))
                            .items_start()
                            .py_1()
                            .border_b_1()
                            .border_color(rgba(0xffffff18))
                            .child(
                                div()
                                    .w(px(155.))
                                    .flex_none()
                                    .text_color(rgb(0xbdbdbd))
                                    .child(key.clone()),
                            )
                            .child(div().flex_1().min_w_0().child(val.clone())),
                    )
                }
                footer = footer.child(button("Copy text", false, cx, |s, cx| {
                    let text = s
                        .tools
                        .meta
                        .entries
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    s.tools.status = "Copied information".into()
                }));
                if t.meta.gps_lat_lon.is_some() {
                    footer = footer.child(action("Show on map", Map))
                }
            }
            Rename => {
                body = body.child("File name").child(
                    div()
                        .border_1()
                        .border_color(rgb(0x64b5f6))
                        .rounded_md()
                        .p_2()
                        .child(
                            div()
                                .when(t.select_all, |d| d.bg(Theme::accent()))
                                .child(format!("{}▏", t.name)),
                        ),
                );
                submit = Some("Rename")
            }
            Delete(permanent) => {
                body = body
                    .child(if count == 1 {
                        name
                    } else {
                        format!("{count} photos")
                    })
                    .child(if permanent {
                        "The file will be removed from disk. This cannot be undone."
                    } else {
                        "You can recover these photos from the Trash."
                    });
                if count == 1 {
                    body = body.child(button(
                        if t.skip {
                            "✓ Never ask again"
                        } else {
                            "Never ask again"
                        },
                        t.skip,
                        cx,
                        |s, _| s.tools.skip = !s.tools.skip,
                    ))
                }
                submit = Some(if permanent {
                    "Delete permanently"
                } else {
                    "Move to Trash"
                })
            }
            Gif => {
                body = body
                    .child(format!("Photos in playback order  ·  {count}"))
                    .child(self.numeric("Delay per frame (ms)", 0, s.delay, cx))
                    .child(self.numeric("Maximum width (px)", 1, s.width, cx))
                    .child(self.numeric("Maximum height (px)", 2, s.height, cx))
                    .child(button("Loop indefinitely", s.repeat, cx, |s, _| {
                        s.tools.settings.repeat = !s.tools.settings.repeat
                    }));
                submit = Some("Create GIF…")
            }
            Print | DirectPrint => {
                if let Some(page) = &t.page {
                    body = body.child(
                        row().justify_center().bg(rgb(0x151515)).p_2().child(
                            img(ImageSource::Render(page.texture.clone()))
                                .w(px(page.size.x))
                                .h(px(page.size.y))
                                .object_fit(ObjectFit::Contain),
                        ),
                    )
                }
                let toggle = |label: &'static str, on: bool, i: usize| {
                    button(label, on, cx, move |app, _| {
                        let p = &mut app.tools.settings;
                        match i {
                            0 => p.letter = !p.letter,
                            1 => p.landscape = !p.landscape,
                            2 => p.horizontal = !p.horizontal,
                            3 => p.vertical = !p.vertical,
                            4 => p.rotation = (p.rotation + 1) % 4,
                            _ => *p = Default::default(),
                        }
                        app.tools.field = None;
                        app.preview_page()
                    })
                };
                body = body
                    .child(
                        row()
                            .flex_wrap()
                            .child(toggle(if s.letter { "Letter" } else { "A4" }, false, 0))
                            .child(toggle("Landscape", s.landscape, 1))
                            .child(toggle("Rotate 90°", false, 4))
                            .child(toggle("Default", false, 5)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .child(toggle("Centre horizontally", s.horizontal, 2))
                            .child(toggle("Centre vertically", s.vertical, 3)),
                    )
                    .child(self.numeric("Margin (mm)", 3, s.margin, cx))
                    .child(self.numeric("Scale (%)", 4, s.scale, cx));
                footer = footer.child(button("Save layout PNG…", false, cx, |s, cx| {
                    s.save_layout(cx)
                }));
                submit = Some("Print")
            }
            _ => {}
        }
        if a != Busy {
            footer = footer.child(button("Close", false, cx, |s, _| s.close_tools()))
        }
        if let Some(label) = submit {
            footer = footer.child(
                button(label, true, cx, |s, cx| s.apply_files(cx))
                    .when(matches!(a, Delete(_)), |d| d.bg(rgb(0xc62828))),
            )
        }
        let panel = column()
            .w(px(520.).min(size.width))
            .max_h((size.height - px(24.)).max(px(100.)))
            .overflow_hidden()
            .p_4()
            .gap_3()
            .bg(rgb(0x303030))
            .rounded(px(14.))
            .shadow_lg()
            .text_color(rgb(0xf5f5f5))
            .text_size(px(14.))
            .font_family(Theme::font())
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(heading),
            )
            .child(body)
            .when(!t.status.is_empty(), |d| d.child(t.status.clone()))
            .child(footer);
        div()
            .absolute()
            .inset_0()
            .occlude()
            .track_focus(&self.dialog_focus)
            .flex()
            .justify_center()
            .items_center()
            .bg(rgba(0x00000080))
            .on_action(cx.listener(|s, _: &CloseMenu, _, cx| s.dismiss_sheet(cx)))
            .on_key_down(cx.listener(|s, e, _, cx| s.file_key(e, cx)))
            .child(panel)
    }
}
