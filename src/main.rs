#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod layout;
mod platform;
mod theme;
mod ui;

use std::borrow::Cow;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowDecorations,
    WindowOptions, px, size,
};

use crate::config::AppConfig;
use crate::ui::KeyboardApp;

const JETBRAINS_MONO_REGULAR: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const JETBRAINS_MONO_MEDIUM: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");
const JETBRAINS_MONO_BOLD: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");

fn main() {
    let config = AppConfig::load();
    let (win_w, win_h) = AppConfig::window_size_for_scale(config.scale);

    Application::new().run(move |cx: &mut App| {
        let _ = cx.text_system().add_fonts(vec![
            Cow::Borrowed(JETBRAINS_MONO_REGULAR),
            Cow::Borrowed(JETBRAINS_MONO_MEDIUM),
            Cow::Borrowed(JETBRAINS_MONO_BOLD),
        ]);

        let bounds = Bounds::centered(None, size(px(win_w), px(win_h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("keyboard viewer".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_decorations: Some(WindowDecorations::Client),
                ..Default::default()
            },
            move |window, cx| {
                let cfg = config.clone();
                cx.new(|cx| KeyboardApp::new(cfg, window, cx))
            },
        )
        .expect("failed to open keyboard-viewer window");

        cx.activate(true);
    });
}
