use gpui::*;
use gpui_component::{Icon, IconName, Sizable};

use crate::app::Glack;
use crate::types::Message;
use crate::ui::compose::ComposeTarget;
use crate::ui::message_row::avatar_color_for_user;

impl Glack {
    pub(crate) fn render_thread_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let thread = self.open_thread.clone().unwrap();
        let reply_count = thread.replies.len();

        let parent_row = render_thread_message(&thread.parent_message, 0);

        let reply_rows: Vec<_> = thread
            .replies
            .iter()
            .enumerate()
            .map(|(i, msg)| render_thread_message(msg, i + 1))
            .collect();

        let compose = self.render_compose(ComposeTarget::Thread, window, cx);

        div()
            .flex()
            .flex_col()
            .w(px(400.))
            .h_full()
            .bg(rgb(0x1a1d21))
            .border_l_1()
            .border_color(rgb(0x313131))
            // Header
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(49.))
                    .px(px(20.))
                    .border_b_1()
                    .border_color(rgb(0x313131))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xffffff))
                                    .child("Thread"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8b8589))
                                    .child(thread.channel_name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id("close-thread")
                            .cursor_pointer()
                            .p_1()
                            .rounded_sm()
                            .hover(|s: StyleRefinement| s.bg(rgb(0x3a3d42)))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_thread();
                                cx.notify();
                            }))
                            .child(
                                Icon::new(IconName::Close)
                                    .with_size(gpui_component::Size::Small)
                                    .text_color(rgb(0x8b8589)),
                            ),
                    ),
            )
            // Thread content (scrollable)
            .child(
                div()
                    .id("thread-messages")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    // Parent message
                    .child(parent_row)
                    // Divider
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px(px(20.))
                            .py_2()
                            .child(div().flex_1().h(px(1.)).bg(rgb(0x3f3244)))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8b8589))
                                    .flex_none()
                                    .child(format!(
                                        "{} {}",
                                        reply_count,
                                        if reply_count == 1 { "reply" } else { "replies" }
                                    )),
                            )
                            .child(div().flex_1().h(px(1.)).bg(rgb(0x3f3244))),
                    )
                    // Replies
                    .children(reply_rows),
            )
            // Compose
            .child(compose)
    }
}

fn render_thread_message(msg: &Message, idx: usize) -> impl IntoElement {
    let initial = msg.user_name.chars().next().unwrap_or('?').to_string();
    let avatar_color = avatar_color_for_user(&msg.user_id);

    div()
        .id(SharedString::from(format!("thread-msg-{idx}")))
        .flex()
        .gap_2()
        .px(px(20.))
        .py_2()
        // Avatar (smaller for thread)
        .child(
            div()
                .flex_none()
                .w(px(28.))
                .h(px(28.))
                .rounded_md()
                .bg(avatar_color)
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(0xffffff))
                .font_weight(FontWeight::BOLD)
                .text_xs()
                .child(initial),
        )
        // Content
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_sm()
                                .text_color(rgb(0xd1d2d3))
                                .child(msg.user_name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x616061))
                                .child(msg.timestamp_display.clone()),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(0xd1d2d3))
                        .child(msg.text.clone()),
                ),
        )
}
