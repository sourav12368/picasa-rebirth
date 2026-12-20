use super::theme::Theme;
use gpui::{prelude::*, *};

pub const MENU_MARGIN: f32 = 8.0;
pub const MENU_ROW_H: f32 = 28.0;
pub const MENU_SEP_H: f32 = 9.0;
pub const MENU_PAD: f32 = 5.0;
pub const SUBMENU_OVERLAP: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEntryKind {
    Item,
    Separator,
}

#[derive(Clone, Debug)]
pub enum MenuRow<A: Copy> {
    Item {
        label: String,
        shortcut: Option<&'static str>,
        checked: bool,
        action: A,
    },
    Submenu {
        label: &'static str,
        items: Vec<MenuRow<A>>,
    },
    Separator,
}

impl<A: Copy> MenuRow<A> {
    pub fn item(label: impl Into<String>, shortcut: Option<&'static str>, checked: bool, action: A) -> Self {
        Self::Item {
            label: label.into(),
            shortcut,
            checked,
            action,
        }
    }

    pub fn submenu(label: &'static str, items: Vec<MenuRow<A>>) -> Self {
        Self::Submenu { label, items }
    }

    pub fn kind(&self) -> MenuEntryKind {
        match self {
            Self::Separator => MenuEntryKind::Separator,
            Self::Item { .. } | Self::Submenu { .. } => MenuEntryKind::Item,
        }
    }
}

pub fn menu_kinds<A: Copy>(rows: &[MenuRow<A>]) -> Vec<MenuEntryKind> {
    rows.iter().map(MenuRow::kind).collect()
}

pub fn actionable_rows<A: Copy>(rows: &[MenuRow<A>]) -> Vec<&MenuRow<A>> {
    rows.iter()
        .filter(|r| !matches!(r, MenuRow::Separator))
        .collect()
}

pub fn estimate_menu_height(kinds: &[MenuEntryKind], viewport_h: f32, margin: f32) -> f32 {
    let content: f32 = kinds
        .iter()
        .map(|k| match k {
            MenuEntryKind::Item => MENU_ROW_H,
            MenuEntryKind::Separator => MENU_SEP_H,
        })
        .sum();
    let max_h = (viewport_h - margin.max(0.) * 2.).max(60.);
    (content + MENU_PAD * 2.).min(max_h)
}

/// Vertical offset from menu top edge to the `target_item_idx`-th actionable row.
pub fn menu_row_y(kinds: &[MenuEntryKind], target_item_idx: usize) -> f32 {
    let mut y = MENU_PAD;
    let mut seen = 0usize;
    for k in kinds {
        match k {
            MenuEntryKind::Separator => y += MENU_SEP_H,
            MenuEntryKind::Item => {
                if seen == target_item_idx {
                    return y;
                }
                seen += 1;
                y += MENU_ROW_H;
            }
        }
    }
    y
}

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

/// Place a submenu beside `parent_origin` at `row_y`, flipping to the left if it would
/// overflow the right edge, and clamping vertically within `viewport`.
pub fn place_submenu(
    parent_origin: Point<f32>,
    parent_w: f32,
    row_y: f32,
    submenu_size: Point<f32>,
    viewport: Point<f32>,
    margin: f32,
) -> Point<f32> {
    let m = margin.max(0.);
    let right_x = parent_origin.x + parent_w - SUBMENU_OVERLAP;
    let left_x = parent_origin.x - submenu_size.x + SUBMENU_OVERLAP;
    let max_x = (viewport.x - submenu_size.x - m).max(m);
    let max_y = (viewport.y - submenu_size.y - m).max(m);
    let x = if right_x + submenu_size.x + m <= viewport.x {
        right_x
    } else if left_x >= m {
        left_x
    } else {
        max_x
    };
    let y = (parent_origin.y + row_y - MENU_PAD).clamp(m, max_y);
    point(x.clamp(m, max_x), y)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKeyOutcome<A: Copy> {
    Ignored,
    Updated,
    Close,
    Trigger(A),
}

pub fn handle_menu_key<A: Copy>(
    key: &str,
    rows: &[MenuRow<A>],
    menu_index: &mut Option<usize>,
    submenu_open: &mut Option<usize>,
    submenu_index: &mut Option<usize>,
) -> MenuKeyOutcome<A> {
    let top = actionable_rows(rows);
    if top.is_empty() {
        return MenuKeyOutcome::Ignored;
    }
    if let Some(sub_parent) = *submenu_open {
        if let Some(MenuRow::Submenu { items, .. }) = top.get(sub_parent).copied() {
            let sub = actionable_rows(items);
            if !sub.is_empty() {
                match key {
                    "down" => {
                        *submenu_index = Some(submenu_index.map_or(0, |i| (i + 1) % sub.len()));
                        return MenuKeyOutcome::Updated;
                    }
                    "up" => {
                        *submenu_index =
                            Some(submenu_index.map_or(sub.len() - 1, |i| (i + sub.len() - 1) % sub.len()));
                        return MenuKeyOutcome::Updated;
                    }
                    "home" => {
                        *submenu_index = Some(0);
                        return MenuKeyOutcome::Updated;
                    }
                    "end" => {
                        *submenu_index = Some(sub.len() - 1);
                        return MenuKeyOutcome::Updated;
                    }
                    "left" | "escape" => {
                        *submenu_open = None;
                        *submenu_index = None;
                        return MenuKeyOutcome::Updated;
                    }
                    "enter" | "space" => {
                        let idx = submenu_index.unwrap_or(0).min(sub.len() - 1);
                        if let MenuRow::Item { action, .. } = sub[idx] {
                            return MenuKeyOutcome::Trigger(*action);
                        }
                        return MenuKeyOutcome::Updated;
                    }
                    "right" => return MenuKeyOutcome::Updated,
                    _ => return MenuKeyOutcome::Ignored,
                }
            }
        }
        *submenu_open = None;
        *submenu_index = None;
    }
    match key {
        "down" => {
            *menu_index = Some(menu_index.map_or(0, |i| (i + 1) % top.len()));
            MenuKeyOutcome::Updated
        }
        "up" => {
            *menu_index = Some(menu_index.map_or(top.len() - 1, |i| (i + top.len() - 1) % top.len()));
            MenuKeyOutcome::Updated
        }
        "home" => {
            *menu_index = Some(0);
            MenuKeyOutcome::Updated
        }
        "end" => {
            *menu_index = Some(top.len() - 1);
            MenuKeyOutcome::Updated
        }
        "right" => {
            let idx = menu_index.unwrap_or(0).min(top.len() - 1);
            if matches!(top[idx], MenuRow::Submenu { .. }) {
                *submenu_open = Some(idx);
                *submenu_index = Some(0);
            }
            MenuKeyOutcome::Updated
        }
        "enter" | "space" => {
            let idx = menu_index.unwrap_or(0).min(top.len() - 1);
            match top[idx] {
                MenuRow::Item { action, .. } => MenuKeyOutcome::Trigger(*action),
                MenuRow::Submenu { .. } => {
                    *submenu_open = Some(idx);
                    *submenu_index = Some(0);
                    MenuKeyOutcome::Updated
                }
                MenuRow::Separator => MenuKeyOutcome::Updated,
            }
        }
        "escape" => MenuKeyOutcome::Close,
        _ => MenuKeyOutcome::Ignored,
    }
}

pub fn check_mark(edge: f32, color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let x = f32::from(b.origin.x);
            let y = f32::from(b.origin.y);
            let s = f32::from(b.size.width).min(f32::from(b.size.height));
            let mut pb = PathBuilder::stroke(px((s * 0.145).max(1.4)));
            pb.move_to(point(px(x + s * 0.16), px(y + s * 0.54)));
            pb.line_to(point(px(x + s * 0.41), px(y + s * 0.78)));
            pb.line_to(point(px(x + s * 0.84), px(y + s * 0.25)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, color);
            }
        },
    )
    .size(px(edge))
    .flex_none()
}

pub fn render_menu_overlay<A: Copy + 'static>(
    id_prefix: &'static str,
    rows: Vec<MenuRow<A>>,
    pointer: Point<f32>,
    viewport: Point<f32>,
    menu_index: Option<usize>,
    submenu_open: Option<usize>,
    submenu_index: Option<usize>,
    t: Theme,
    on_action: impl Fn(A, &mut Window, &mut App) + Clone + 'static,
    on_hover_top: impl Fn(usize, bool, &mut Window, &mut App) + Clone + 'static,
    on_hover_sub: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    on_open_sub: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let menu_w = (viewport.x - MENU_MARGIN * 2.).clamp(140., 240.);
    let max_h = (viewport.y - MENU_MARGIN * 2.).max(60.);
    let kinds = menu_kinds(&rows);
    let est_h = estimate_menu_height(&kinds, viewport.y, MENU_MARGIN);
    let origin = place_menu(pointer, point(menu_w, est_h), viewport, MENU_MARGIN);

    let active_sub_items: Option<(usize, Vec<MenuRow<A>>)> = submenu_open.and_then(|parent_idx| {
        let mut seen = 0usize;
        for r in &rows {
            if let MenuRow::Separator = r {
                continue;
            }
            if seen == parent_idx {
                if let MenuRow::Submenu { items, .. } = r {
                    return Some((parent_idx, items.clone()));
                }
                return None;
            }
            seen += 1;
        }
        None
    });

    let build_panel = |panel_id: (&'static str, usize),
                       w: f32,
                       panel_rows: Vec<MenuRow<A>>,
                       active_idx: Option<usize>,
                       is_sub: bool,
                       on_action: Box<dyn Fn(A, &mut Window, &mut App)>,
                       on_hover_row: Box<dyn Fn(usize, bool, &mut Window, &mut App)>,
                       on_click_sub: Box<dyn Fn(usize, &mut Window, &mut App)>| {
        let on_action = std::rc::Rc::new(on_action);
        let on_hover_row = std::rc::Rc::new(on_hover_row);
        let on_click_sub = std::rc::Rc::new(on_click_sub);
        let mut card = div()
            .id(panel_id)
            .w(px(w))
            .max_h(px(max_h))
            .overflow_y_scroll()
            .bg(t.raised)
            .border_1()
            .border_color(t.separator)
            .shadow_lg()
            .rounded(px(10.))
            .p(px(MENU_PAD))
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        let mut item_idx = 0usize;
        for r in panel_rows {
            match r {
                MenuRow::Separator => {
                    card = card.child(
                        div()
                            .mx(px(10.))
                            .my(px(4.))
                            .h(px(1.))
                            .flex_none()
                            .bg(t.separator),
                    );
                }
                MenuRow::Item {
                    label,
                    shortcut,
                    checked,
                    action,
                } => {
                    let idx = item_idx;
                    item_idx += 1;
                    let selected = active_idx == Some(idx);
                    let fg = if selected { Theme::on_accent() } else { t.label };
                    let muted = if selected {
                        rgba(0xffffffd9)
                    } else {
                        t.secondary.into()
                    };
                    let on_act = on_action.clone();
                    let on_hov = on_hover_row.clone();
                    let row_el = div()
                        .id((if is_sub { "msub-it" } else { "mtop-it" }, idx))
                        .w_full()
                        .h(px(MENU_ROW_H))
                        .px(px(8.))
                        .rounded(px(5.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .flex_none()
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(fg)
                        .when(selected, |d| d.bg(Theme::accent()))
                        .on_hover(move |hovered, win, cx| {
                            if *hovered {
                                on_hov(idx, false, win, cx);
                            }
                        })
                        .on_click(move |_, win, cx| {
                            on_act(action, win, cx);
                        })
                        .child(
                            div()
                                .w(px(16.))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .when(checked, |d| d.child(check_mark(12., fg))),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(label))
                        .when_some(shortcut, |d, sc| {
                            d.child(
                                div()
                                    .pl(px(14.))
                                    .flex_none()
                                    .text_size(px(12.))
                                    .text_color(muted)
                                    .child(sc),
                            )
                        });
                    card = card.child(row_el);
                }
                MenuRow::Submenu { label, .. } => {
                    let idx = item_idx;
                    item_idx += 1;
                    let selected = active_idx == Some(idx) || (!is_sub && submenu_open == Some(idx));
                    let fg = if selected { Theme::on_accent() } else { t.label };
                    let on_hov = on_hover_row.clone();
                    let on_sub = on_click_sub.clone();
                    let row_el = div()
                        .id((if is_sub { "msub-sb" } else { "mtop-sb" }, idx))
                        .w_full()
                        .h(px(MENU_ROW_H))
                        .px(px(8.))
                        .rounded(px(5.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .flex_none()
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(fg)
                        .when(selected, |d| d.bg(Theme::accent()))
                        .on_hover(move |hovered, win, cx| {
                            if *hovered {
                                on_hov(idx, true, win, cx);
                            }
                        })
                        .on_click(move |_, win, cx| {
                            on_sub(idx, win, cx);
                        })
                        .child(div().w(px(16.)).flex_none())
                        .child(div().flex_1().min_w_0().truncate().child(label))
                        .child(
                            svg()
                                .path("caret-right")
                                .size(px(12.))
                                .flex_none()
                                .text_color(if selected {
                                    Theme::on_accent()
                                } else {
                                    t.secondary
                                }),
                        );
                    card = card.child(row_el);
                }
            }
        }
        card
    };

    let dismiss_l = on_dismiss.clone();
    let dismiss_r = on_dismiss;
    let on_act_top = on_action.clone();
    let on_hov_top = on_hover_top;
    let on_sub_top = on_open_sub;
    let parent_active = if active_sub_items.is_some() {
        submenu_open
    } else {
        menu_index
    };
    let parent_card = build_panel(
        (id_prefix, 0),
        menu_w,
        rows,
        parent_active,
        false,
        Box::new(move |a, w, cx| on_act_top(a, w, cx)),
        Box::new(move |idx, is_sub, w, cx| on_hov_top(idx, is_sub, w, cx)),
        Box::new(move |idx, w, cx| on_sub_top(idx, w, cx)),
    );

    let mut layer = div()
        .id((id_prefix, 99usize))
        .relative()
        .w(px(viewport.x))
        .h(px(viewport.y))
        .child(
            div()
                .id((id_prefix, 100usize))
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    cx.stop_propagation();
                    dismiss_l(w, cx);
                })
                .on_mouse_down(MouseButton::Right, move |_, w, cx| {
                    cx.stop_propagation();
                    dismiss_r(w, cx);
                }),
        )
        .child(
            div()
                .absolute()
                .left(px(origin.x))
                .top(px(origin.y))
                .child(parent_card),
        );

    if let Some((parent_idx, sub_items)) = active_sub_items {
        let sub_w = (viewport.x - MENU_MARGIN * 2.).clamp(140., 250.);
        let sub_kinds = menu_kinds(&sub_items);
        let sub_h = estimate_menu_height(&sub_kinds, viewport.y, MENU_MARGIN);
        let row_y = menu_row_y(&kinds, parent_idx);
        let sub_origin = place_submenu(origin, menu_w, row_y, point(sub_w, sub_h), viewport, MENU_MARGIN);
        let sub_card = build_panel(
            (id_prefix, 1),
            sub_w,
            sub_items,
            submenu_index,
            true,
            Box::new(move |a, w, cx| on_action(a, w, cx)),
            Box::new(move |idx, _, w, cx| on_hover_sub(idx, w, cx)),
            Box::new(|_, _, _| {}),
        );
        layer = layer.child(
            div()
                .absolute()
                .left(px(sub_origin.x))
                .top(px(sub_origin.y))
                .child(sub_card),
        );
    }

    deferred(
        anchored()
            .position(point(px(0.), px(0.)))
            .anchor(Anchor::TopLeft)
            .child(layer),
    )
    .priority(2)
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
    use super::{
        estimate_menu_height, handle_menu_key, menu_row_y, place_menu, place_submenu,
        MenuEntryKind, MenuKeyOutcome, MenuRow, MENU_PAD, MENU_ROW_H, MENU_SEP_H, SUBMENU_OVERLAP,
    };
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

    #[test]
    fn submenu_placement_flips_left_and_clamps_vertically() {
        let vp = point(1280., 720.);
        let sub_sz = point(240., 320.);
        // Opens to the right of parent when room exists.
        let p_right = place_submenu(point(300., 120.), 230., 100., sub_sz, vp, 8.);
        assert_eq!(p_right.x, 300. + 230. - SUBMENU_OVERLAP);
        assert_eq!(p_right.y, 120. + 100. - MENU_PAD);

        // Flips to the left when parent is near the right edge.
        let p_left = place_submenu(point(1030., 120.), 230., 100., sub_sz, vp, 8.);
        assert_eq!(p_left.x, 1030. - 240. + SUBMENU_OVERLAP);

        // Clamps vertically so bottom stays within margin.
        let p_bot = place_submenu(point(300., 500.), 230., 200., sub_sz, vp, 8.);
        assert_eq!(p_bot.y, 720. - 320. - 8.);

        // Height estimate caps to viewport minus margins.
        let many = vec![MenuEntryKind::Item; 40];
        assert_eq!(estimate_menu_height(&many, 500., 8.), 484.);

        // Row y accounts for separators.
        let kinds = [
            MenuEntryKind::Item,
            MenuEntryKind::Separator,
            MenuEntryKind::Item,
        ];
        assert_eq!(menu_row_y(&kinds, 0), MENU_PAD);
        assert_eq!(menu_row_y(&kinds, 1), MENU_PAD + MENU_ROW_H + MENU_SEP_H);
    }

    #[test]
    fn menu_keyboard_navigation_opens_closes_and_triggers_submenus() {
        let rows = vec![
            MenuRow::item("Edit", None, false, 1),
            MenuRow::Separator,
            MenuRow::submenu(
                "View",
                vec![
                    MenuRow::item("Zoom in", Some("+"), false, 10),
                    MenuRow::Separator,
                    MenuRow::item("Fit", Some("0"), true, 11),
                ],
            ),
        ];
        let mut idx = Some(0);
        let mut sub_open = None;
        let mut sub_idx = None;

        // Down skips separator to View submenu (actionable index 1).
        assert_eq!(
            handle_menu_key("down", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Updated
        );
        assert_eq!(idx, Some(1));

        // Right opens View submenu at index 0.
        assert_eq!(
            handle_menu_key("right", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Updated
        );
        assert_eq!(sub_open, Some(1));
        assert_eq!(sub_idx, Some(0));

        // Down inside submenu skips separator to Fit (index 1).
        assert_eq!(
            handle_menu_key("down", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Updated
        );
        assert_eq!(sub_idx, Some(1));

        // Enter triggers Fit (11).
        assert_eq!(
            handle_menu_key("enter", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Trigger(11)
        );

        // Left closes submenu, keeping parent menu open on View.
        assert_eq!(
            handle_menu_key("left", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Updated
        );
        assert_eq!(sub_open, None);
        assert_eq!(idx, Some(1));

        // Escape with no submenu open closes whole menu.
        assert_eq!(
            handle_menu_key("escape", &rows, &mut idx, &mut sub_open, &mut sub_idx),
            MenuKeyOutcome::Close
        );
    }
}
