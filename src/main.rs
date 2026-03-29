mod app;
mod db;
mod mock;
mod slack;
mod types;
mod ui;

use gpui::prelude::*;

fn main() {
    env_logger::init();

    let db = db::Database::new().expect("Failed to initialize database");
    db.migrate().expect("Failed to run migrations");

    gpui::Application::new().run(|cx: &mut gpui::App| {
        gpui_component::init(cx);

        let bounds = gpui::Bounds::centered(
            None,
            gpui::size(gpui::px(1400.), gpui::px(900.)),
            cx,
        );

        cx.open_window(
            gpui::WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| app::Glack::new(window, cx));
                cx.new(|cx| gpui_component::Root::new(view, window, cx))
            },
        )
        .unwrap();

        cx.activate(true);
    });
}
