use super::theme::Theme;
use gpui::{prelude::*, *};

/// Compute the top-left origin for a context menu at `pointer` inside `viewport`,
/// flipping left/up if it would overflow right/bottom, and clamping with `margin`.
pub fn place_menu(pointer: Point<f32>, menu_size: Point<f32>, viewport: Point<f32>, margin: f32) -> Point<f32> {
    let m = margin.max(0.);
    let max_x = (viewport.x - menu_size.x - m).max(m);
    let max_y = (viewport.y - menu_size.y - m).max(m);
    let x = if pointer.x + menu_size.x + m > viewport.x && pointer.x - menu_size.x >= m {
        pointer.x - menu_size.x
    } else {
        pointer.x
    };
    let y = if pointer.y + menu_size.y + m > viewport.y && pointer.y - menu_size.y >= m {
        pointer.y - menu_size.y
    } else {
        pointer.y
    };
    point(x.clamp(m, max_x), y.clamp(m, max_y))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Borderless,
    Destructive,
}

pub fn row() -> Div {
    div().flex().items_center().gap(px(8.))
}

pub fn col() -> Div {
    div().flex().flex_col().gap(px(8.))
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: BtnKind,
    t: Theme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (bg, fg, hover_bg) = match kind {
        BtnKind::Primary => (Theme::accent(), Theme::on_accent(), Theme::accent_hover()),
        BtnKind::Secondary => (t.control_fill, t.label, t.control_hover),
        BtnKind::Borderless => (rgba(0x00000000), t.accent_text, t.hover),
        BtnKind::Destructive => (t.destructive_tint, t.destructive, t.destructive_tint),
    };
    div()
        .id(id)
        .h(px(28.))
        .px(px(12.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .cursor_pointer()
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .when(kind == BtnKind::Primary, |d| {
            d.font_weight(FontWeight::SEMIBOLD)
        })
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, w, cx| on_click(w, cx))
        .child(label.into())
}

pub fn key_cap(label: impl Into<SharedString>, active: bool, t: Theme) -> Div {
    div()
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .border_1()
        .border_color(if active { Theme::accent() } else { t.separator })
        .bg(if active { t.tint } else { t.control_fill })
        .text_color(if active { t.accent_text } else { t.label })
        .text_size(px(11.))
        .flex_none()
        .child(label.into())
}

pub fn section_group(title: Option<&'static str>, rows: Vec<AnyElement>, t: Theme) -> Div {
    let mut card = div()
        .w_full()
        .rounded(px(10.))
        .bg(t.grouped)
        .border_1()
        .border_color(t.separator)
        .overflow_hidden()
        .flex()
        .flex_col();
    let last = rows.len().saturating_sub(1);
    for (i, item) in rows.into_iter().enumerate() {
        card = card.child(item);
        if i < last {
            card = card.child(div().mx(px(12.)).h(px(1.)).bg(t.separator));
        }
    }
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when_some(title, |d, heading| {
            d.child(
                div()
                    .pl(px(12.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.secondary)
                    .child(heading),
            )
        })
        .child(card)
}

pub fn setting_row(
    label: impl Into<SharedString>,
    desc: Option<&'static str>,
    control: impl IntoElement,
    t: Theme,
) -> Div {
    div()
        .w_full()
        .min_h(px(if desc.is_some() { 44. } else { 36. }))
        .px(px(12.))
        .py(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.label)
                        .child(label.into()),
                )
                .when_some(desc, |d, text| {
                    d.child(
                        div()
                            .text_size(px(11.))
                            .text_color(t.secondary)
                            .child(text),
                    )
                }),
        )
        .child(div().flex_none().child(control))
}

pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    t: Theme,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(38.))
        .h(px(22.))
        .p(px(2.))
        .rounded_full()
        .cursor_pointer()
        .flex()
        .items_center()
        .when(checked, |d| d.justify_end().bg(Theme::accent()))
        .when(!checked, |d| d.justify_start().bg(t.control_hover))
        .on_click(move |_, w, cx| on_toggle(w, cx))
        .child(div().size(px(18.)).rounded_full().bg(rgb(0xffffff)).shadow_sm())
}

pub fn segmented(
    id_prefix: &'static str,
    labels: &[&'static str],
    selected: usize,
    t: Theme,
    dark: bool,
    on_select: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
) -> Div {
    let thumb = if dark { rgb(0x616161) } else { rgb(0xffffff) };
    let mut track = div()
        .h(px(28.))
        .p(px(2.))
        .rounded(px(8.))
        .bg(t.control_fill)
        .flex()
        .items_center()
        .gap(px(2.));
    for (i, &label) in labels.iter().enumerate() {
        let active = i == selected;
        let cb = on_select.clone();
        track = track.child(
            div()
                .id((id_prefix, i))
                .h(px(24.))
                .px(px(8.))
                .rounded(px(6.))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .when(active, |d| {
                    d.bg(thumb)
                        .text_color(t.label)
                        .font_weight(FontWeight::MEDIUM)
                        .shadow_sm()
                })
                .when(!active, |d| {
                    d.text_color(t.secondary).hover(move |s| s.bg(t.hover))
                })
                .on_click(move |_, w, cx| cb(i, w, cx))
                .child(label),
        );
    }
    track
}

pub fn step_slider(
    id: impl Into<ElementId>,
    value: f32,
    min: f32,
    max: f32,
    readout: String,
    t: Theme,
    on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> Div {
    let width = 136.0_f32;
    let ratio = ((value - min) / (max - min).max(1e-5)).clamp(0., 1.);
    let bounds_cell = std::rc::Rc::new(std::cell::Cell::new((0.0_f32, width)));
    let capture_cell = bounds_cell.clone();
    row()
        .gap(px(8.))
        .child(
            div()
                .relative()
                .id(id)
                .w(px(width))
                .h(px(24.))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                    let (x, tw) = bounds_cell.get();
                    if tw > 0. {
                        let r = ((f32::from(e.position.x) - x) / tw).clamp(0., 1.);
                        on_change(min + r * (max - min), w, cx);
                    }
                    cx.stop_propagation();
                })
                .child(
                    canvas(
                        move |b, _, _| {
                            capture_cell.set((f32::from(b.origin.x), f32::from(b.size.width)));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .left_0()
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .bg(t.control_hover),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .left_0()
                        .w(px(width * ratio))
                        .h(px(4.))
                        .rounded_full()
                        .bg(Theme::accent()),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(4.))
                        .left(px((width * ratio - 8.).clamp(0., width - 16.)))
                        .size(px(16.))
                        .rounded_full()
                        .bg(rgb(0xffffff))
                        .border_1()
                        .border_color(rgba(0x00000026))
                        .shadow_sm(),
                ),
        )
        .child(
            div()
                .w(px(42.))
                .text_right()
                .text_size(px(11.))
                .text_color(t.secondary)
                .child(readout),
        )
}

#[cfg(test)]
mod tests {
    use super::place_menu;
    use gpui::point;

    #[test]
    fn menu_placement_stays_inside_window_and_flips_at_edges() {
        let vp = point(1280., 720.);
        let sz = point(240., 300.);
        let m = 8.;

        // Middle of window: opens right at pointer.
        assert_eq!(place_menu(point(500., 250.), sz, vp, m), point(500., 250.));
        // Near right edge: flips left of pointer.
        assert_eq!(place_menu(point(1200., 200.), sz, vp, m), point(960., 200.));
        // Near bottom edge: flips above pointer.
        assert_eq!(place_menu(point(400., 650.), sz, vp, m), point(400., 350.));
        // Near bottom-right corner: flips both left and up.
        assert_eq!(place_menu(point(1260., 700.), sz, vp, m), point(1020., 400.));
        // Outside top-left / inside margin: clamped to margin.
        assert_eq!(place_menu(point(-10., 2.), sz, vp, m), point(8., 8.));
        // Tiny window smaller than menu: clamped to margin without panicking.
        assert_eq!(
            place_menu(point(100., 100.), sz, point(180., 200.), m),
            point(8., 8.)
        );
    }
}
