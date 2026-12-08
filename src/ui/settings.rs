use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, Context, Entity, FocusHandle, KeyDownEvent, MouseButton, SharedString, Window,
    div, px,
};

use crate::config::{GlyphMode, KeyboardLayoutId};
use crate::platform::start_window_drag;
use crate::theme::DalgonaTheme;

use super::KeyboardApp;

pub const SETTINGS_WINDOW_WIDTH: f32 = 430.0;
pub const SETTINGS_WINDOW_HEIGHT: f32 = 404.0;

const TITLEBAR_HEIGHT_PX: f32 = 30.0;
const OPACITY_PRESETS: &[f32] = &[0.65, 0.80, 0.90, 1.0];
const SIZE_PRESETS: &[(&str, f32)] =
    &[("75%", 0.75), ("100%", 1.0), ("120%", 1.20), ("135%", 1.35)];

pub struct SettingsWindow {
    app: Entity<KeyboardApp>,
    keyboard_window: AnyWindowHandle,
    focus_handle: FocusHandle,
}

impl SettingsWindow {
    pub fn new(
        app: Entity<KeyboardApp>,
        keyboard_window: AnyWindowHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);

        cx.observe(&app, |_, _, cx| {
            cx.notify();
        })
        .detach();

        Self {
            app,
            keyboard_window,
            focus_handle,
        }
    }

    fn update_keyboard(
        &self,
        settings_window: &mut Window,
        cx: &mut Context<Self>,
        keep_focus: bool,
        f: impl FnOnce(&mut KeyboardApp, &mut Window, &mut Context<KeyboardApp>),
    ) {
        let app = self.app.clone();
        let _ = self.keyboard_window.update(cx, |_, kb_window, cx| {
            app.update(cx, |app, cx| {
                f(app, kb_window, cx);
            });
        });

        // Window::resize dispatches SetWindowPos on the foreground executor; re-activate
        // the settings window on the following tick so repeated clicks stay focused here.
        if keep_focus {
            cx.spawn_in(settings_window, async move |_, cx| {
                let _ = cx.update(|win, _| {
                    win.activate_window();
                });
            })
            .detach();
        }
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-titlebar")
            .h(px(TITLEBAR_HEIGHT_PX))
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .bg(DalgonaTheme::surface())
            .border_b_1()
            .border_color(DalgonaTheme::border_subtle())
            .child(
                div()
                    .id("settings-titlebar-drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .text_size(px(11.))
                    .text_color(DalgonaTheme::text_bright())
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        cx.stop_propagation();
                        start_window_drag(window);
                    })
                    .child("keyboard viewer — settings"),
            )
            .child(
                div()
                    .id("settings-win-close")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h_full()
                    .cursor_pointer()
                    .text_size(px(18.))
                    .font_weight(gpui::FontWeight::THIN)
                    .text_color(DalgonaTheme::text())
                    .hover(|s| {
                        s.bg(DalgonaTheme::danger())
                            .text_color(DalgonaTheme::text_bright())
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(|_this, _ev, window, _cx| {
                        window.remove_window();
                    }))
                    .child("\u{00D7}"),
            )
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cfg = self.app.read(cx).config.clone();
        let scale_pct = format!("{}%", (cfg.scale * 100.0).round() as i32);
        let opacity_pct = format!("{}%", (cfg.opacity * 100.0).round() as i32);

        let mut rows = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .p(px(14.))
            .child(setting_row(
                "glyph mode",
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(pill_btn(
                        "set-mode-marshmallow",
                        GlyphMode::Marshmallow.label(),
                        cfg.glyph_mode == GlyphMode::Marshmallow,
                        cx.listener(|this, _ev, _win, cx| {
                            this.app.update(cx, |app, cx| {
                                app.set_glyph_mode(GlyphMode::Marshmallow, cx);
                            });
                        }),
                    ))
                    .child(pill_btn(
                        "set-mode-dual",
                        GlyphMode::Dual.label(),
                        cfg.glyph_mode == GlyphMode::Dual,
                        cx.listener(|this, _ev, _win, cx| {
                            this.app.update(cx, |app, cx| {
                                app.set_glyph_mode(GlyphMode::Dual, cx);
                            });
                        }),
                    )),
            ))
            .child(setting_row(
                "primary layout",
                layout_selector("set-primary", cfg.primary_layout, cx, |app, layout, cx| {
                    app.config.primary_layout = layout;
                    app.config.save();
                    cx.notify();
                }),
            ));

        if cfg.glyph_mode == GlyphMode::Dual {
            rows = rows.child(setting_row(
                "secondary layout",
                layout_selector(
                    "set-secondary",
                    cfg.secondary_layout,
                    cx,
                    |app, layout, cx| {
                        app.config.secondary_layout = layout;
                        app.config.save();
                        cx.notify();
                    },
                ),
            ));
        }

        rows = rows
            .child(setting_row(
                "scale",
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(action_btn(
                        "set-scale-dec",
                        "-",
                        cx.listener(|this, _ev, window, cx| {
                            this.update_keyboard(window, cx, true, |app, kb_win, cx| {
                                let next = ((app.config.scale * 20.0).round() - 1.0) / 20.0;
                                app.set_scale(next, kb_win, cx);
                            });
                        }),
                    ))
                    .child(
                        div()
                            .w(px(44.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(DalgonaTheme::text_bright())
                            .child(scale_pct),
                    )
                    .child(action_btn(
                        "set-scale-inc",
                        "+",
                        cx.listener(|this, _ev, window, cx| {
                            this.update_keyboard(window, cx, true, |app, kb_win, cx| {
                                let next = ((app.config.scale * 20.0).round() + 1.0) / 20.0;
                                app.set_scale(next, kb_win, cx);
                            });
                        }),
                    ))
                    .child(action_btn(
                        "set-scale-fit",
                        "fit",
                        cx.listener(|this, _ev, window, cx| {
                            this.update_keyboard(window, cx, true, |app, kb_win, cx| {
                                app.fit_window_to_scale(kb_win);
                                cx.notify();
                            });
                        }),
                    )),
            ))
            .child(setting_row("size presets", {
                let mut group = div().flex().items_center().gap(px(4.));
                for &(label, scale) in SIZE_PRESETS {
                    let active = (cfg.scale - scale).abs() < 0.02;
                    let id = SharedString::from(format!("set-size-{label}"));
                    group = group.child(pill_btn(
                        id,
                        label,
                        active,
                        cx.listener(move |this, _ev, window, cx| {
                            this.update_keyboard(window, cx, true, |app, kb_win, cx| {
                                app.set_scale(scale, kb_win, cx);
                            });
                        }),
                    ));
                }
                group
            }))
            .child(setting_row(
                "opacity",
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(action_btn(
                        "set-opacity-dec",
                        "-",
                        cx.listener(|this, _ev, window, cx| {
                            this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                                let next = ((app.config.opacity * 20.0).round() - 1.0) / 20.0;
                                app.set_opacity(next, kb_win, cx);
                            });
                        }),
                    ))
                    .child(
                        div()
                            .w(px(44.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(DalgonaTheme::text_bright())
                            .child(opacity_pct),
                    )
                    .child(action_btn(
                        "set-opacity-inc",
                        "+",
                        cx.listener(|this, _ev, window, cx| {
                            this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                                let next = ((app.config.opacity * 20.0).round() + 1.0) / 20.0;
                                app.set_opacity(next, kb_win, cx);
                            });
                        }),
                    )),
            ))
            .child(setting_row("opacity presets", {
                let mut group = div().flex().items_center().gap(px(4.));
                for &op in OPACITY_PRESETS {
                    let pct = (op * 100.0).round() as i32;
                    let active = (cfg.opacity - op).abs() < 0.02;
                    let id = SharedString::from(format!("set-op-{pct}"));
                    let label = format!("{pct}%");
                    group = group.child(pill_btn_owned(
                        id,
                        label,
                        active,
                        cx.listener(move |this, _ev, window, cx| {
                            this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                                app.set_opacity(op, kb_win, cx);
                            });
                        }),
                    ));
                }
                group
            }))
            .child(setting_row(
                "always on top",
                pill_btn(
                    "set-aot",
                    if cfg.always_on_top { "on" } else { "off" },
                    cfg.always_on_top,
                    cx.listener(|this, _ev, window, cx| {
                        this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                            app.set_always_on_top(!app.config.always_on_top, kb_win, cx);
                        });
                    }),
                ),
            ))
            .child(setting_row(
                "hide from taskbar",
                pill_btn(
                    "set-toolwindow",
                    if cfg.hide_from_taskbar { "on" } else { "off" },
                    cfg.hide_from_taskbar,
                    cx.listener(|this, _ev, window, cx| {
                        this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                            app.set_hide_from_taskbar(!app.config.hide_from_taskbar, kb_win, cx);
                        });
                    }),
                ),
            ))
            .child(setting_row(
                "click-through",
                pill_btn(
                    "set-click-through",
                    if cfg.click_through { "on" } else { "off" },
                    cfg.click_through,
                    cx.listener(|this, _ev, window, cx| {
                        this.update_keyboard(window, cx, false, |app, kb_win, cx| {
                            app.set_click_through(!app.config.click_through, kb_win, cx);
                        });
                    }),
                ),
            ));

        div()
            .id("settings-window-root")
            .track_focus(&self.focus_handle)
            .flex()
            .flex_col()
            .size_full()
            .bg(DalgonaTheme::bg())
            .border_1()
            .border_color(DalgonaTheme::border())
            .font_family(DalgonaTheme::FONT_MONO)
            .text_color(DalgonaTheme::text())
            .on_key_down(cx.listener(|_this, ev: &KeyDownEvent, window, _cx| {
                if ev.keystroke.key == "escape" {
                    window.remove_window();
                }
            }))
            .child(self.render_titlebar(cx))
            .child(
                div()
                    .id("settings-window-body")
                    .flex_1()
                    .overflow_y_scroll()
                    .child(rows),
            )
    }
}

fn layout_selector(
    prefix: &'static str,
    selected: KeyboardLayoutId,
    cx: &mut Context<SettingsWindow>,
    on_select: impl Fn(&mut KeyboardApp, KeyboardLayoutId, &mut Context<KeyboardApp>) + Copy + 'static,
) -> impl IntoElement {
    let mut group = div().flex().items_center().gap(px(4.));
    for &layout in KeyboardLayoutId::ALL {
        let id = SharedString::from(format!("{prefix}-{}", layout.badge()));
        group = group.child(pill_btn(
            id,
            layout.short_name(),
            selected == layout,
            cx.listener(move |this, _ev, _win, cx| {
                this.app.update(cx, |app, cx| {
                    on_select(app, layout, cx);
                });
            }),
        ));
    }
    group
}

fn setting_row(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .min_h(px(24.))
        .gap(px(8.))
        .child(
            div()
                .text_size(px(11.))
                .text_color(DalgonaTheme::text())
                .flex_shrink_0()
                .child(label),
        )
        .child(control)
}

fn pill_btn(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    pill_btn_owned(id, label.to_string(), active, on_click)
}

fn pill_btn_owned(
    id: impl Into<gpui::ElementId>,
    label: String,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(22.))
        .px(px(8.))
        .bg(if active {
            DalgonaTheme::accent()
        } else {
            DalgonaTheme::control_bg()
        })
        .border_1()
        .border_color(if active {
            DalgonaTheme::accent()
        } else {
            DalgonaTheme::border()
        })
        .text_size(px(11.))
        .text_color(if active {
            DalgonaTheme::on_accent()
        } else {
            DalgonaTheme::text()
        })
        .cursor_pointer()
        .hover(move |s| {
            if active {
                s
            } else {
                s.bg(DalgonaTheme::raised())
                    .text_color(DalgonaTheme::text_bright())
            }
        })
        .on_click(on_click)
        .child(label)
}

fn action_btn(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    pill_btn(id, label, false, on_click)
}
