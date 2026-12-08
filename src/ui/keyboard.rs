use gpui::prelude::*;
use gpui::{Context, MouseButton, Window, div, px};

use crate::config::{BASE_PAD_PX, GlyphMode};
use crate::layout::{KeySpec, ROWS_60, flat_key_index};
use crate::platform::{start_window_drag, start_window_resize_se};
use crate::theme::DalgonaTheme;

use super::KeyboardApp;

pub fn render_keyboard(
    app: &KeyboardApp,
    window: &Window,
    cx: &mut Context<KeyboardApp>,
) -> impl IntoElement + use<> {
    let vp = window.viewport_size();
    let vp_w: f32 = vp.width.into();
    let vp_h: f32 = vp.height.into();

    let pad = (BASE_PAD_PX * app.config.scale).clamp(4.0, 14.0);
    let avail_w = (vp_w - pad * 2.0).max(120.0);
    let avail_h = (vp_h - pad * 2.0).max(50.0);

    // Fit 15.0u x 5.0u cleanly inside the current window viewport.
    let unit = (avail_w / 15.0).min(avail_h / 5.0).max(12.0);
    let gap = (unit * 0.09).clamp(1.5, 5.0);

    let mode = app.config.glyph_mode;
    let primary_layout = app.config.primary_layout;
    let secondary_layout = app.config.secondary_layout;
    let pressed_mask = app.pressed_mask;
    let caps_on = app.caps_lock_on;
    let show_resize_grip = app.hovered && !app.config.click_through;

    let mut board = div().flex().flex_col().gap(px(gap));

    for (row_idx, row) in ROWS_60.iter().enumerate() {
        let mut row_div = div().flex().items_center().gap(px(gap));
        for (col_idx, key) in row.iter().enumerate() {
            let bit = flat_key_index(row_idx, col_idx);
            let is_pressed = (pressed_mask & (1u64 << bit)) != 0;
            let is_caps_active = caps_on && key.vk == 0x14;
            let key_w = (key.width_u * unit - gap).max(8.0);
            let key_h = (unit - gap).max(8.0);

            row_div = row_div.child(render_keycap(
                key,
                key_w,
                key_h,
                unit,
                mode,
                primary_layout,
                secondary_layout,
                is_pressed,
                is_caps_active,
            ));
        }
        board = board.child(row_div);
    }

    let mut container = div()
        .id("keyboard-canvas")
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h_full()
        .p(px(pad))
        .bg(DalgonaTheme::bg())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _ev, window, _cx| {
                if !this.config.click_through {
                    start_window_drag(window);
                }
            }),
        )
        .child(board);

    if show_resize_grip {
        container = container.child(
            div()
                .id("resize-grip-se")
                .absolute()
                .right(px(1.))
                .bottom(px(1.))
                .w(px(12.))
                .h(px(12.))
                .cursor_nwse_resize()
                .flex()
                .items_end()
                .justify_end()
                .p(px(2.))
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    cx.stop_propagation();
                    start_window_resize_se(window);
                })
                .child(
                    div()
                        .w(px(5.))
                        .h(px(5.))
                        .border_r_1()
                        .border_b_1()
                        .border_color(DalgonaTheme::muted()),
                ),
        );
    }

    container
}

#[allow(clippy::too_many_arguments)]
fn render_keycap(
    key: &KeySpec,
    width: f32,
    height: f32,
    unit: f32,
    mode: GlyphMode,
    primary_layout: crate::config::KeyboardLayoutId,
    secondary_layout: crate::config::KeyboardLayoutId,
    is_pressed: bool,
    is_caps_active: bool,
) -> impl IntoElement {
    let bg = if is_pressed {
        DalgonaTheme::accent()
    } else if key.is_modifier {
        DalgonaTheme::bg()
    } else {
        DalgonaTheme::surface()
    };

    let border = if is_pressed {
        DalgonaTheme::accent()
    } else if is_caps_active {
        DalgonaTheme::warm_mid()
    } else {
        DalgonaTheme::border()
    };

    let primary = key.glyph_for(primary_layout);
    let secondary = key.glyph_for(secondary_layout);
    let show_dual = mode == GlyphMode::Dual && !key.is_modifier && primary != secondary;

    let base = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .overflow_hidden()
        .bg(bg)
        .border_1()
        .border_color(border)
        .rounded(px(2.));

    if show_dual {
        let primary_sz = (unit * 0.27).clamp(7.0, 16.0);
        let secondary_sz = (unit * 0.34).clamp(8.0, 20.0);
        let inset_x = (unit * 0.12).clamp(2.5, 6.0);
        let inset_y = (unit * 0.06).clamp(1.0, 4.0);

        let primary_color = if is_pressed {
            DalgonaTheme::on_accent()
        } else {
            DalgonaTheme::muted()
        };
        let secondary_color = if is_pressed {
            DalgonaTheme::on_accent()
        } else {
            DalgonaTheme::accent()
        };

        base.child(
            div()
                .absolute()
                .top(px(inset_y))
                .left(px(inset_x))
                .line_height(px(primary_sz * 1.05))
                .text_size(px(primary_sz))
                .text_color(primary_color)
                .child(primary),
        )
        .child(
            div()
                .absolute()
                .bottom(px(inset_y))
                .right(px(inset_x))
                .line_height(px(secondary_sz * 1.05))
                .text_size(px(secondary_sz))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(secondary_color)
                .child(secondary),
        )
    } else {
        // Marshmallow centered glyph (and modifiers/shared keys in Dual mode)
        let font_sz = if key.is_modifier {
            (unit * 0.24).clamp(7.0, 13.0)
        } else {
            (unit * 0.38).clamp(8.0, 22.0)
        };
        let text_color = if is_pressed {
            DalgonaTheme::on_accent()
        } else if is_caps_active {
            DalgonaTheme::accent()
        } else if key.is_modifier {
            DalgonaTheme::muted()
        } else {
            DalgonaTheme::text_bright()
        };

        base.flex()
            .items_center()
            .justify_center()
            .text_size(px(font_sz))
            .font_weight(if key.is_modifier {
                gpui::FontWeight::NORMAL
            } else {
                gpui::FontWeight::MEDIUM
            })
            .text_color(text_color)
            .child(primary)
    }
}
