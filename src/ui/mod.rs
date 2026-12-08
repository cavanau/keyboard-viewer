pub mod keyboard;
pub mod settings;

use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, App, Bounds, Context, FocusHandle, TitlebarOptions, WeakEntity, Window,
    WindowBounds, WindowDecorations, WindowHandle, WindowOptions, div, px, size,
};

use crate::config::{
    AppConfig, DockPosition, GlyphMode, MAX_OPACITY, MAX_SCALE, MIN_OPACITY, MIN_SCALE,
};
use crate::platform::{
    TrayCommand, TrayHandle, TrayState, apply_window_flags, bring_hwnd_to_front, dock_hwnd,
    poll_pressed_keys, set_window_visible, window_hwnd,
};
use crate::theme::DalgonaTheme;

use self::settings::{SETTINGS_WINDOW_HEIGHT, SETTINGS_WINDOW_WIDTH, SettingsWindow};

/// Root view and state controller for the always-on-top keyboard overlay window.
pub struct KeyboardApp {
    pub config: AppConfig,
    pub pressed_mask: u64,
    pub caps_lock_on: bool,
    pub hovered: bool,
    pub window_visible: bool,
    pub focus_handle: FocusHandle,
    settings_window: Option<WindowHandle<SettingsWindow>>,
    tray: TrayHandle,
}

impl KeyboardApp {
    /// Initializes the keyboard overlay state, applies window flags, and starts the poller.
    pub fn new(config: AppConfig, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tray_state = TrayState {
            click_through: config.click_through,
            always_on_top: config.always_on_top,
            visible: true,
            glyph_mode: config.glyph_mode,
        };
        let (tray, tray_rx) = TrayHandle::start(tray_state);
        let focus_handle = cx.focus_handle();
        let kb_window_handle = window.window_handle();

        apply_window_flags(
            window,
            config.always_on_top,
            config.click_through,
            config.opacity,
            config.hide_from_taskbar,
        );

        // Background poller: global key state + system tray commands.
        // Uses `cx.spawn` (AsyncApp) rather than `cx.spawn_in` so opening a second window
        // never runs while the keyboard window is mutably borrowed.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(10))
                    .await;

                let (mask, caps) = poll_pressed_keys();
                let mut cmds = Vec::new();
                while let Ok(cmd) = tray_rx.try_recv() {
                    cmds.push(cmd);
                }

                let mut open_settings = false;
                let updated = kb_window_handle.update(cx, |_, window, cx| {
                    let Some(app_entity) = this.upgrade() else {
                        return false;
                    };
                    app_entity.update(cx, |app, cx| {
                        let mut dirty = false;
                        if app.pressed_mask != mask || app.caps_lock_on != caps {
                            app.pressed_mask = mask;
                            app.caps_lock_on = caps;
                            dirty = true;
                        }
                        for cmd in cmds {
                            if cmd == TrayCommand::OpenSettings {
                                open_settings = true;
                            } else {
                                app.handle_tray_command(cmd, window, cx);
                                dirty = true;
                            }
                        }
                        if dirty {
                            cx.notify();
                        }
                    });
                    true
                });

                match updated {
                    Ok(true) => {}
                    _ => break,
                }

                if open_settings {
                    let _ = cx.update(|cx| {
                        open_or_focus_settings_window(&this, kb_window_handle, cx);
                    });
                }
            }
        })
        .detach();

        Self {
            config,
            pressed_mask: 0,
            caps_lock_on: false,
            hovered: false,
            window_visible: true,
            focus_handle,
            settings_window: None,
            tray,
        }
    }

    fn sync_tray_state(&self) {
        self.tray.update_state(TrayState {
            click_through: self.config.click_through,
            always_on_top: self.config.always_on_top,
            visible: self.window_visible,
            glyph_mode: self.config.glyph_mode,
        });
    }

    fn apply_flags(&self, window: &Window) {
        apply_window_flags(
            window,
            self.config.always_on_top,
            self.config.click_through,
            self.config.opacity,
            self.config.hide_from_taskbar,
        );
    }

    /// Updates the active glyph mode and persists it to disk.
    pub fn set_glyph_mode(&mut self, mode: GlyphMode, cx: &mut Context<Self>) {
        self.config.glyph_mode = mode;
        self.config.save();
        self.sync_tray_state();
        cx.notify();
    }

    /// Updates the keyboard scale factor, persists it, and resizes the overlay window.
    pub fn set_scale(&mut self, scale: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.config.scale = scale.clamp(MIN_SCALE, MAX_SCALE);
        self.config.save();
        self.fit_window_to_scale(window);
        cx.notify();
    }

    /// Resizes the overlay window to match the current scale factor.
    pub fn fit_window_to_scale(&self, window: &mut Window) {
        let (w, h) = AppConfig::window_size_for_scale(self.config.scale);
        window.resize(size(px(w), px(h)));
    }

    /// Updates the window opacity and applies the layered window attribute.
    pub fn set_opacity(&mut self, opacity: f32, window: &Window, cx: &mut Context<Self>) {
        self.config.opacity = opacity.clamp(MIN_OPACITY, MAX_OPACITY);
        self.config.save();
        self.apply_flags(window);
        cx.notify();
    }

    /// Toggles the always-on-top window flag.
    pub fn set_always_on_top(&mut self, enabled: bool, window: &Window, cx: &mut Context<Self>) {
        self.config.always_on_top = enabled;
        self.config.save();
        self.apply_flags(window);
        self.sync_tray_state();
        cx.notify();
    }

    /// Toggles whether the overlay window is hidden from the Windows taskbar.
    pub fn set_hide_from_taskbar(&mut self, hidden: bool, window: &Window, cx: &mut Context<Self>) {
        self.config.hide_from_taskbar = hidden;
        self.config.save();
        self.apply_flags(window);
        cx.notify();
    }

    /// Toggles click-through input transparency on the overlay window.
    pub fn set_click_through(&mut self, enabled: bool, window: &Window, cx: &mut Context<Self>) {
        self.config.click_through = enabled;
        if enabled {
            self.hovered = false;
        }
        self.config.save();
        self.apply_flags(window);
        self.sync_tray_state();
        cx.notify();
    }

    /// Docks the overlay window to a predefined anchor on its current monitor.
    pub fn dock_window(&self, pos: DockPosition, window: &Window, cx: &mut Context<Self>) {
        if let Some(hwnd) = window_hwnd(window) {
            cx.foreground_executor()
                .spawn(async move {
                    dock_hwnd(hwnd, pos);
                })
                .detach();
        }
    }

    /// Shuts down the system tray thread and exits the application.
    pub fn quit_app(&mut self, cx: &mut Context<Self>) {
        self.tray.shutdown();
        cx.quit();
    }

    fn handle_tray_command(
        &mut self,
        cmd: TrayCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match cmd {
            TrayCommand::ToggleClickThrough => {
                self.set_click_through(!self.config.click_through, window, cx);
            }
            TrayCommand::ToggleAlwaysOnTop => {
                self.set_always_on_top(!self.config.always_on_top, window, cx);
            }
            TrayCommand::ToggleVisible => {
                self.window_visible = !self.window_visible;
                set_window_visible(
                    window,
                    self.window_visible,
                    self.window_visible && !self.config.click_through,
                );
                if self.window_visible {
                    self.apply_flags(window);
                }
                self.sync_tray_state();
            }
            TrayCommand::ShowAndFocus => {
                self.window_visible = true;
                set_window_visible(window, true, !self.config.click_through);
                self.apply_flags(window);
                self.sync_tray_state();
            }
            TrayCommand::SetGlyphMode(mode) => {
                self.set_glyph_mode(mode, cx);
            }
            TrayCommand::Dock(pos) => {
                self.dock_window(pos, window, cx);
            }
            TrayCommand::OpenSettings => {}
            TrayCommand::Quit => {
                self.quit_app(cx);
            }
        }
    }
}

/// Opens the settings window, or brings it to the foreground if already open.
fn open_or_focus_settings_window(
    app_weak: &WeakEntity<KeyboardApp>,
    kb_window_handle: AnyWindowHandle,
    cx: &mut App,
) {
    let Some(app_entity) = app_weak.upgrade() else {
        return;
    };

    if let Some(handle) = app_entity.read(cx).settings_window {
        let existing_hwnd = handle.update(cx, |_, settings_win, _| {
            settings_win.activate_window();
            window_hwnd(settings_win)
        });
        if let Ok(hwnd_opt) = existing_hwnd {
            if let Some(hwnd) = hwnd_opt {
                cx.foreground_executor()
                    .spawn(async move {
                        bring_hwnd_to_front(hwnd);
                    })
                    .detach();
            }
            return;
        }
        app_entity.update(cx, |app, _| {
            app.settings_window = None;
        });
    }

    let bounds = Bounds::centered(
        None,
        size(px(SETTINGS_WINDOW_WIDTH), px(SETTINGS_WINDOW_HEIGHT)),
        cx,
    );

    let app_for_view = app_entity.clone();
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("keyboard viewer — settings".into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_decorations: Some(WindowDecorations::Client),
            ..Default::default()
        },
        move |settings_win, cx| {
            cx.new(|cx| SettingsWindow::new(app_for_view, kb_window_handle, settings_win, cx))
        },
    );

    if let Ok(handle) = opened {
        app_entity.update(cx, |app, _| {
            app.settings_window = Some(handle);
        });
        cx.activate(true);

        if let Ok(Some(hwnd)) = handle.update(cx, |_, settings_win, _| window_hwnd(settings_win)) {
            cx.foreground_executor()
                .spawn(async move {
                    bring_hwnd_to_front(hwnd);
                })
                .detach();
        }
    }
}

impl Render for KeyboardApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("keyboard-viewer-root")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .bg(DalgonaTheme::bg())
            .border_1()
            .border_color(DalgonaTheme::border())
            .font_family(DalgonaTheme::FONT_MONO)
            .text_color(DalgonaTheme::text())
            .on_hover(cx.listener(|this, hovered: &bool, _win, cx| {
                if this.hovered != *hovered {
                    this.hovered = *hovered;
                    cx.notify();
                }
            }))
            .child(keyboard::render_keyboard(self, window, cx))
    }
}
