mod actions;
mod app;
mod db;
mod mock;
mod mrkdwn;
mod slack;
mod types;
mod ui;

use actions::*;
use gpui::prelude::*;
use gpui::KeyBinding;

fn main() {
    dotenvy::dotenv().ok();
    env_logger::init();

    let db = db::Database::new().expect("Failed to initialize database");
    db.migrate().expect("Failed to run migrations");

    let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
    let tokio_handle = rt.handle().clone();

    gpui::Application::new().run(move |cx: &mut gpui::App| {
        gpui_component::init(cx);

        // Register keybindings
        cx.bind_keys([
            KeyBinding::new("cmd-k", QuickSwitcher, None),
            KeyBinding::new("alt-up", PrevChannel, None),
            KeyBinding::new("alt-down", NextChannel, None),
        ]);

        let bounds = gpui::Bounds::centered(
            None,
            gpui::size(gpui::px(1400.), gpui::px(900.)),
            cx,
        );

        let handle = tokio_handle.clone();
        cx.open_window(
            gpui::WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| app::Glack::new(window, cx, handle));
                cx.new(|cx| gpui_component::Root::new(view, window, cx))
            },
        )
        .unwrap();

        cx.activate(true);
    });
}
