use gpui::*;
use gpui_component::{Icon, IconName, Sizable};

use crate::app::Glack;
use crate::types::Message;

impl Glack {
    pub(crate) fn render_message_row(
        &mut self,
        msg: &Message,
        msg_idx: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_hovered = self.hovered_message == Some(msg_idx);
        let initial = msg.user_name.chars().next().unwrap_or('?').to_string();
        let avatar_color = avatar_color_for_user(&msg.user_id);

        // Reply count indicator
        let reply_indicator = if msg.reply_count > 0 {
            let count = msg.reply_count;
            Some(
                div()
                    .id(SharedString::from(format!("replies-{msg_idx}")))
                    .flex()
                    .items_center()
                    .gap_1()
                    .pt_1()
                    .px_1()
                    .cursor_pointer()
                    .rounded_sm()
                    .hover(|s: StyleRefinement| s.bg(rgb(0x27292d)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_thread_for(msg_idx);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x1d9bd1))
                            .child(format!(
                                "{} {}",
                                count,
                                if count == 1 { "reply" } else { "replies" }
                            )),
                    ),
            )
        } else {
            None
        };

        // Hover action bar (reply button)
        let hover_bar = if is_hovered {
            Some(
                div()
                    .absolute()
                    .top(px(-12.))
                    .right(px(20.))
                    .flex()
                    .items_center()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x3f3244))
                    .bg(rgb(0x222529))
                    .shadow_sm()
                    .px_1()
                    .py(px(2.))
                    .child(
                        div()
                            .id(SharedString::from(format!("reply-btn-{msg_idx}")))
                            .cursor_pointer()
                            .p_1()
                            .rounded_sm()
                            .hover(|s: StyleRefinement| s.bg(rgb(0x3a3d42)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_thread_for(msg_idx);
                                cx.notify();
                            }))
                            .child(
                                Icon::new(IconName::Undo2)
                                    .with_size(gpui_component::Size::XSmall)
                                    .text_color(rgb(0xbcabbc)),
                            ),
                    ),
            )
        } else {
            None
        };

        div()
            .id(SharedString::from(format!("msg-{msg_idx}")))
            .relative()
            .flex()
            .gap_2()
            .px(px(20.))
            .py_2()
            .hover(|s: StyleRefinement| s.bg(rgb(0x222529)))
            .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                if *hovered {
                    this.hovered_message = Some(msg_idx);
                } else if this.hovered_message == Some(msg_idx) {
                    this.hovered_message = None;
                }
                cx.notify();
            }))
            // Avatar
            .child(
                div()
                    .flex_none()
                    .w(px(36.))
                    .h(px(36.))
                    .rounded_md()
                    .bg(avatar_color)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(0xffffff))
                    .font_weight(FontWeight::BOLD)
                    .text_sm()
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
                    )
                    .children(reply_indicator),
            )
            // Hover bar
            .children(hover_bar)
    }
}

pub(crate) fn avatar_color_for_user(user_id: &str) -> Hsla {
    let colors = [
        rgb(0x4a154b), // purple
        rgb(0x1264a3), // blue
        rgb(0x2bac76), // green
        rgb(0xe01e5a), // red
        rgb(0xecb22e), // yellow
        rgb(0x36c5f0), // light blue
    ];
    let hash = user_id.bytes().fold(0usize, |acc, b| acc.wrapping_add(b as usize));
    colors[hash % colors.len()].into()
}
