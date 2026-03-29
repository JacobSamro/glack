mod app;
mod db;
mod slack;
mod types;

use gpui::prelude::*;

fn main() {
    env_logger::init();

    let db = db::Database::new().expect("Failed to initialize database");
    db.migrate().expect("Failed to run migrations");

    gpui::Application::new().run(|cx: &mut gpui::App| {
        gpui_component::init(cx);

        let bounds = gpui::Bounds::centered(
            None,
            gpui::size(gpui::px(1200.), gpui::px(800.)),
            cx,
        );

        cx.open_window(
            gpui::WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|_| app::Glack::new());
                cx.new(|cx| gpui_component::Root::new(view, window, cx))
            },
        )
        .unwrap();

        cx.activate(true);
    });
}
