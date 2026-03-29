use gpui::*;

use crate::app::Glack;
use crate::ui::compose::ComposeTarget;

impl Glack {
    pub(crate) fn render_chat_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let channel_name = self.current_channel_name();
        let msgs = self.current_messages().to_vec();

        let rows: Vec<_> = msgs
            .iter()
            .enumerate()
            .map(|(i, msg)| self.render_message_row(msg, i, window, cx))
            .collect();

        let compose = self.render_compose(ComposeTarget::Chat, window, cx);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .bg(rgb(0x1a1d21))
            // Channel header
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(49.))
                    .px(px(20.))
                    .border_b_1()
                    .border_color(rgb(0x313131))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(channel_name),
                    ),
            )
            // Messages
            .child(
                div()
                    .id("messages")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .children(rows),
            )
            // Compose
            .child(compose)
    }
}
