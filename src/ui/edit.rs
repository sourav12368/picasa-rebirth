use super::library::icon;
use crate::{
    app::Photos,
    commands::Command,
    config::BackgroundMode,
    edit::{CROP_PRESETS, FX, TONE, TOOLS},
};
use gpui::{prelude::*, *};

fn row() -> Div {
    div().flex().items_center().gap(px(8.))
}
fn col() -> Div {
    div().flex().flex_col()
}
fn button(
    name: impl Into<SharedString>,
    on: bool,
    cx: &Context<Photos>,
    act: impl Fn(&mut Photos, &mut Context<Photos>) + 'static,
) -> Stateful<Div> {
    let label = name.into();
    row()
        .id(label.clone())
        .px(px(10.))
        .h(px(30.))
        .flex_none()
        .rounded(px(7.))
        .justify_center()
        .cursor_pointer()
        .bg(if on {
            rgba(0x1976d2ff)
        } else {
            rgba(0xffffff17)
        })
        .hover(|d| d.bg(rgba(0x1976d2cf)))
        .when(matches!(label.as_ref(), "Undo" | "Redo"), |d| {
            d.gap_0().px(px(5.)).child(icon(
                if label == "Undo" {
                    "arrow-u-up-left"
                } else {
                    "arrow-u-up-right"
                },
                14.,
                rgb(0xffffff),
            ))
        })
        .child(label)
        .on_click(cx.listener(move |s, _, _, cx| {
            act(s, cx);
            cx.notify()
        }))
}
impl Photos {
    pub(super) fn edit_overlay(&self, mut photo: Div, cx: &Context<Self>) -> Div {
        let v = &self.viewer;
        let Some(surface) = &v.surface else {
            return photo;
        };
        let origin = v.viewport * 0.5 + v.pan - surface.size * (v.zoom * 0.5);
        let e = &self.edit;
        if let Some(r) = e.selection {
            let x = origin.x + r.x as f32 * v.zoom;
            let y = origin.y + r.y as f32 * v.zoom;
            let w = r.w as f32 * v.zoom;
            let h = r.h as f32 * v.zoom;
            photo = photo.child(
                div()
                    .absolute()
                    .top(px(y))
                    .left(px(x))
                    .w(px(w))
                    .h(px(h))
                    .border(px(1.5))
                    .border_color(rgba(0x008bffbf))
                    .bg(rgba(0x008bff18)),
            );
            if e.start.is_none() && e.right.is_none() {
                let mut bar = row()
                    .absolute()
                    .flex_wrap()
                    .top(px((y + h + 5.).clamp(0., (v.viewport.y - 94.).max(0.))))
                    .left(px(x.clamp(0., (v.viewport.x - 450.).max(0.))))
                    .bg(rgba(0x212121f5))
                    .p_1()
                    .rounded_md()
                    .text_size(px(12.))
                    .occlude()
                    .child(format!("{} × {}", r.w, r.h))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
                for name in ["Crop", "Copy", "Delete", "Inpaint", "Clear"] {
                    bar = bar.child(button(name, name == "Crop", cx, move |s, _| {
                        s.crop_action(name)
                    }))
                }
                photo = photo.child(bar)
            }
        }
        if let Some(p) = e.cursor {
            if e.brush.is_some() || matches!(e.tool, "Erase" | "Key" | "Red-eye" | "Retouch") {
                let size = if e.brush == Some("Key") || e.tool == "Key" {
                    self.config.remover_size
                } else {
                    self.config.eraser_size
                };
                let [w, h] = size.map(|n| (n as f32 * v.zoom).max(4.));
                photo = photo.child(
                    div()
                        .absolute()
                        .top(px(p.y - h / 2.))
                        .left(px(p.x - w / 2.))
                        .w(px(w))
                        .h(px(h))
                        .border_1()
                        .border_color(rgba(0x88888888)),
                )
            }
        }
        if e.tool == "Text" {
            let p = e
                .location
                .unwrap_or(point(surface.size.x * 0.1, surface.size.y * 0.5))
                * v.zoom
                + origin;
            let size = (surface.size.x / 22.).clamp(12., 180.) * v.zoom;
            photo = photo.child(
                div()
                    .absolute()
                    .left(px(p.x))
                    .top(px(p.y - size))
                    .text_size(px(size))
                    .child(e.caption.clone()),
            )
        }
        photo
    }
    fn adjust(&mut self, i: usize, r: f32, reset: bool) {
        let r = if reset { 0.5 } else { r.clamp(0., 1.) };
        match i {
            0..=14 => self.edit.tone[i] = r * 2. - 1.,
            15 => self.edit.amount = r,
            16 => self.edit.angle = (r - 0.5) * 90.,
            17 => {
                self.edit.tolerance = (80. * r).round() as u8;
                return;
            }
            18 => {
                self.config.eraser_size = [1 + (255. * r).round() as u32; 2];
                return;
            }
            _ => {
                self.config.remover_size = [1 + (31. * r).round() as u32; 2];
                return;
            }
        }
        self.preview_edit(reset)
    }
    fn slider(&self, i: usize, w: f32, cx: &Context<Self>) -> impl IntoElement {
        let e = &self.edit;
        let (name, val, r) = match i {
            0..=14 => (TONE[i], e.tone[i] * 100., (e.tone[i] + 1.) / 2.),
            15 => ("Amount", e.amount * 100., e.amount),
            16 => ("Angle", e.angle, e.angle / 90. + 0.5),
            17 => ("Tolerance", e.tolerance as f32, e.tolerance as f32 / 80.),
            18 => (
                "Eraser size",
                self.config.eraser_size[0] as f32,
                (self.config.eraser_size[0] as f32 - 1.) / 255.,
            ),
            _ => (
                "Key sample size",
                self.config.remover_size[0] as f32,
                (self.config.remover_size[0] as f32 - 1.) / 31.,
            ),
        };
        let x = (w - 12.) * r + 6.;
        let start = if i < 15 || i == 16 { w / 2. } else { 0. };
        let percent = move |x: Pixels, win: &Window| {
            (f32::from(x) - f32::from(win.viewport_size().width) + w + 10.) / (w - 12.)
        };
        col()
            .h(px(52.))
            .flex_none()
            .child(
                row()
                    .justify_between()
                    .child(name)
                    .child(div().text_color(rgb(0xbdbdbd)).child(format!("{val:.0}"))),
            )
            .child(
                div()
                    .id(("adjust", i))
                    .cursor_pointer()
                    .relative()
                    .w(px(w))
                    .h(px(28.))
                    .child(
                        div()
                            .absolute()
                            .w_full()
                            .h(px(2.))
                            .top(px(13.))
                            .bg(rgba(0xffffff47)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(start.min(x)))
                            .top(px(13.))
                            .h(px(2.))
                            .w(px((x - start).abs()))
                            .bg(rgb(0x64b5f6)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(x - 6.))
                            .top(px(8.))
                            .size(px(12.))
                            .rounded_full()
                            .bg(rgb(0xffffff)),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, win, cx| {
                            s.edit.slider = Some(i);
                            s.adjust(
                                i,
                                percent(e.position.x, win),
                                e.click_count == 2 || e.modifiers.alt,
                            );
                            cx.notify()
                        }),
                    )
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, win, cx| {
                        if s.edit.slider == Some(i) && e.dragging() {
                            s.adjust(i, percent(e.position.x, win), false);
                            cx.notify()
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |s, _, _, cx| {
                            s.edit_end();
                            if i >= 18 {
                                s.config.save()
                            }
                            cx.notify()
                        }),
                    ),
            )
    }
    fn basic(&self, w: f32, cx: &Context<Self>) -> Div {
        let e = &self.edit;
        let mut body = col().gap_2();
        if e.tool.is_empty() {
            for pair in TOOLS.chunks(2) {
                let mut line = row().flex_none();
                for &(tool, glyph) in pair {
                    line = line.child(
                        col()
                            .id(tool)
                            .flex_1()
                            .h(px(64.))
                            .rounded(px(14.))
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .cursor_pointer()
                            .bg(if tool == "Auto enhance" {
                                rgba(0x64b5f633)
                            } else {
                                rgba(0xffffff14)
                            })
                            .hover(|d| d.bg(rgba(0xffffff28)))
                            .child(icon(
                                glyph,
                                20.,
                                if tool == "Auto enhance" {
                                    rgb(0x90caf9)
                                } else {
                                    rgb(0xffffff)
                                },
                            ))
                            .child(tool)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.choose_tool(tool);
                                cx.notify()
                            })),
                    )
                }
                body = body.child(line)
            }
            return body.child(button("Noise removal", false, cx, |s, _| {
                if let Some(i) = s.pixels() {
                    s.commit_pixels(crate::effects::apply_noise_removal_shader2(i, 1.2))
                }
            }));
        }
        body = body.child(row().justify_between().child(e.tool).child(button(
            "Back",
            false,
            cx,
            |s, _| {
                s.edit_cancel();
                s.edit.selection = None
            },
        )));
        match e.tool {
            "Crop" => {
                let mut ratios = row()
                    .flex_wrap()
                    .child(button("Original", false, cx, |s, _| {
                        s.edit.aspect = s
                            .pixels()
                            .map(|i| f64::from(i.width()) / f64::from(i.height()));
                        s.select_visible()
                    }));
                for (i, &(name, ratio)) in CROP_PRESETS.iter().enumerate() {
                    if !e.more && ![0, 1, 7, 9].contains(&i) {
                        continue;
                    }
                    ratios = ratios.child(button(
                        name.trim_start_matches("Crop "),
                        e.aspect == ratio,
                        cx,
                        move |s, _| {
                            s.edit.aspect = ratio;
                            s.select_visible()
                        },
                    ))
                }
                body = body
                    .child("Drag across the image to select a crop.")
                    .child(ratios.child(button(
                        if e.more { "Less" } else { "More" },
                        false,
                        cx,
                        |s, _| s.edit.more = !s.edit.more,
                    )))
                    .child(button("Select visible area", false, cx, |s, _| {
                        s.select_visible()
                    }))
            }
            "Straighten" => body = body.child(self.slider(16, w, cx)),
            "Resize" => {
                if let Some(i) = self.pixels() {
                    body = body.child(format!("Original   {} × {} px", i.width(), i.height()))
                }
                for (i, (label, n)) in [("Width", e.width), ("Height", e.height)]
                    .into_iter()
                    .enumerate()
                {
                    let shown = if e.input == Some(i) {
                        format!("{}|", e.buffer)
                    } else {
                        n.to_string()
                    };
                    body = body.child(row().justify_between().child(label).child(button(
                        format!("{label}   {shown} px"),
                        e.input == Some(i),
                        cx,
                        move |s, _| {
                            s.edit.input = Some(i);
                            s.edit.buffer.clear()
                        },
                    )))
                }
                body = body.child(button("Lock proportions", e.locked, cx, |s, _| {
                    s.edit.locked = !s.edit.locked;
                    s.resize_edit(0, s.edit.width)
                }))
            }
            "Rotate" | "Flip" => {
                let rotate = e.tool == "Rotate";
                for b in [false, true] {
                    let op = if rotate {
                        Command::Rotate(b)
                    } else {
                        Command::Mirror(b)
                    };
                    body = body.child(button(
                        match (rotate, b) {
                            (true, true) => "Clockwise",
                            (true, false) => "Counterclockwise",
                            (false, true) => "Horizontal",
                            _ => "Vertical",
                        },
                        false,
                        cx,
                        move |s, _| s.edit_transform(op),
                    ))
                }
            }
            "Text" => {
                body = body
                    .child("Type your caption. Click the photo to place it.")
                    .child(button(
                        format!("{}|", e.caption),
                        e.input == Some(2),
                        cx,
                        |s, _| s.edit.input = Some(2),
                    ))
            }
            "Colour picker" => body = body.child("Click a pixel to set the viewer background."),
            "Retouch" | "Red-eye" => {
                body = body
                    .child("Drag over the area to correct.")
                    .child(self.slider(18, w, cx))
            }
            "Remove background" | "Erase" | "Key" => {
                body = body
                    .child(self.slider(17, w, cx))
                    .child(button("Remove matching edges", true, cx, |s, _| {
                        s.edit.tool = "Remove background";
                        s.edit_apply()
                    }))
                    .child("Choose a fill")
                    .child(
                        row()
                            .flex_wrap()
                            .child(button(
                                "Transparent",
                                self.config.background == BackgroundMode::Transparent,
                                cx,
                                |s, _| s.config.background = BackgroundMode::Transparent,
                            ))
                            .child(button(
                                "White",
                                self.config.background == BackgroundMode::White,
                                cx,
                                |s, _| s.config.background = BackgroundMode::White,
                            ))
                            .child(button(
                                "Black",
                                self.config.background == BackgroundMode::Black,
                                cx,
                                |s, _| s.config.background = BackgroundMode::Black,
                            )),
                    )
                    .child(button(
                        "Erase · Ctrl+Shift",
                        e.tool == "Erase",
                        cx,
                        |s, _| s.edit.tool = "Erase",
                    ))
                    .child(self.slider(18, w, cx))
                    .child(button(
                        "Replace colour · Ctrl+Alt",
                        e.tool == "Key",
                        cx,
                        |s, _| s.edit.tool = "Key",
                    ))
                    .child(self.slider(19, w, cx))
            }
            _ => body = body.child("Previewing light, contrast and saturation."),
        }
        body
    }
    pub(super) fn edit_panel(&self, win: &mut Window, cx: &Context<Self>) -> impl IntoElement {
        let e = &self.edit;
        let full = f32::from(win.viewport_size().width);
        let narrow = full < 640.;
        let panel = full.min(320.);
        let w = (panel - 32.).max(30.);
        let offset = if narrow {
            0.
        } else {
            panel - e.panel_width(full)
        };
        if offset > 0. {
            win.request_animation_frame()
        }
        let mut tabs = row().px(px(12.)).h(px(52.)).flex_none().justify_center();
        for (i, name) in ["Basic Fixes", "Tuning", "Effects"].into_iter().enumerate() {
            tabs = tabs.child(
                row()
                    .id(name)
                    .flex_1()
                    .gap(px(4.))
                    .justify_center()
                    .rounded(px(7.))
                    .h(px(30.))
                    .cursor_pointer()
                    .bg(if e.tab == i {
                        rgba(0x1976d2ff)
                    } else {
                        rgba(0xffffff17)
                    })
                    .when(panel >= 300., |d| {
                        d.child(icon(
                            ["magic-wand", "sliders", "sparkle"][i],
                            14.,
                            rgb(0xffffff),
                        ))
                    })
                    .child(name)
                    .hover(|d| d.bg(rgba(0x1976d2cf)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.edit_open(i);
                        cx.notify()
                    })),
            )
        }
        let mut body = col().gap_2();
        match e.tab {
            0 => body = self.basic(w, cx),
            1 => {
                for i in 0..TONE.len() {
                    body = body.child(self.slider(i, w, cx))
                }
                body = body.child(button("Negative", e.negative, cx, |s, _| {
                    s.edit.negative = !s.edit.negative;
                    s.preview_edit(true)
                }))
            }
            _ => {
                if e.effect != 0 {
                    body = body.child(self.slider(15, w, cx))
                }
                for (j, pair) in e.previews.chunks(2).enumerate() {
                    let mut line = row().flex_none();
                    for (n, surf) in pair.iter().enumerate() {
                        let i = j * 2 + n;
                        line = line.child(
                            col()
                                .id(("fx", i))
                                .cursor_pointer()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .w(px((w - 8.) * 0.5))
                                        .h(px((w - 8.) * 52. / 140.))
                                        .rounded_md()
                                        .overflow_hidden()
                                        .when(e.effect == i, |d| {
                                            d.border_2().border_color(rgb(0x64b5f6))
                                        })
                                        .child(
                                            img(ImageSource::Render(surf.texture.clone()))
                                                .size_full()
                                                .object_fit(ObjectFit::Cover),
                                        ),
                                )
                                .child(FX[i])
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.edit.effect = i;
                                    s.preview_edit(true);
                                    cx.notify()
                                })),
                        )
                    }
                    body = body.child(line)
                }
            }
        }
        let pending = e.preview || matches!(e.tool, "Text" | "Resize" | "Crop" | "Straighten");
        let mut root = col()
            .absolute()
            .right(px(-offset))
            .top(px(if narrow {
                (self.viewer.viewport.y * 0.38).min(190.)
            } else if cfg!(windows) && !win.is_fullscreen() && !self.overlay.system {
                32.
            } else {
                0.
            }))
            .bottom_0()
            .w(px(panel))
            .bg(rgba(0x1c1c1ef5))
            .border_l_1()
            .border_color(rgba(0xffffff1f))
            .text_size(px(13.))
            .occlude()
            .child(tabs)
            .child(
                div()
                    .id(("edit-body", e.tab))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .child(body.pb_3()),
            );
        if !e.notice.is_empty() {
            root = root.child(
                div()
                    .px_3()
                    .text_color(rgb(0x90caf9))
                    .child(e.notice.clone()),
            )
        }
        if pending {
            root = root.child(
                row()
                    .px_3()
                    .justify_end()
                    .child(button("Cancel", false, cx, |s, _| {
                        s.edit_cancel();
                        s.edit.selection = None
                    }))
                    .child(button("Apply", true, cx, |s, _| s.edit_apply())),
            )
        }
        root.child(
            row()
                .h(px(56.))
                .flex_none()
                .px_3()
                .justify_between()
                .child(button("Undo", false, cx, |s, _| s.edit_history(false)))
                .child(button("Redo", false, cx, |s, _| s.edit_history(true)))
                .child(button("Reset", false, cx, |s, cx| s.load_current(0, cx)))
                .child(button("Done", !pending, cx, |s, _| s.edit_done())),
        )
    }
}
