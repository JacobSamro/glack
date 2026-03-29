use gpui::*;
use gpui::prelude::*;

use crate::types::{Channel, Message};

pub struct Glack {
    channels: Vec<Channel>,
    selected_channel: usize,
    messages: Vec<Vec<Message>>,
}

impl Glack {
    pub fn new() -> Self {
        Self {
            channels: mock_channels(),
            selected_channel: 0,
            messages: mock_messages(),
        }
    }
}

impl Render for Glack {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected_channel;

        // -- Sidebar -----------------------------------------------------------
        let channel_items = self
            .channels
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let is_sel = i == selected;
                div()
                    .id(SharedString::from(format!("ch-{i}")))
                    .flex()
                    .items_center()
                    .px_3()
                    .py(px(5.))
                    .mx_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_sel, |d: Stateful<Div>| d.bg(rgb(0x1264a3)))
                    .when(!is_sel, |d: Stateful<Div>| {
                        d.hover(|s: StyleRefinement| s.bg(rgb(0x27292d)))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.selected_channel = i;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(if is_sel {
                                rgb(0xffffff)
                            } else {
                                rgb(0xbcabbc)
                            })
                            .child(format!("# {}", ch.name)),
                    )
            })
            .collect::<Vec<_>>();

        let sidebar = div()
            .flex()
            .flex_col()
            .w(px(260.))
            .h_full()
            .bg(rgb(0x19171d))
            .border_r_1()
            .border_color(rgb(0x3f3244))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(49.))
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(0x3f3244))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child("Glack"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .py_3()
                    .gap(px(1.))
                    .child(
                        div()
                            .px_4()
                            .pb_1()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0x8b8589))
                            .child("Channels"),
                    )
                    .children(channel_items),
            );

        // -- Chat panel --------------------------------------------------------
        let channel = &self.channels[selected];
        let msgs = &self.messages[selected];

        let message_rows = msgs
            .iter()
            .enumerate()
            .map(|(i, msg)| {
                let initial = msg
                    .user_name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_string();

                div()
                    .id(SharedString::from(format!("msg-{i}")))
                    .flex()
                    .gap_2()
                    .px(px(20.))
                    .py_2()
                    .hover(|s| s.bg(rgb(0x222529)))
                    .child(
                        // avatar
                        div()
                            .flex_none()
                            .w(px(36.))
                            .h(px(36.))
                            .rounded_md()
                            .bg(rgb(0x4a154b))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::BOLD)
                            .text_sm()
                            .child(initial),
                    )
                    .child(
                        // content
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
            })
            .collect::<Vec<_>>();

        let chat = div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .bg(rgb(0x1a1d21))
            .child(
                // channel header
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
                            .child(format!("# {}", channel.name)),
                    ),
            )
            .child(
                // messages
                div()
                    .id("messages")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .children(message_rows),
            )
            .child(
                // compose
                div()
                    .mx(px(20.))
                    .mb_4()
                    .p_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(0x565856))
                    .bg(rgb(0x222529))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x8b8589))
                            .child(format!("Message #{}", channel.name)),
                    ),
            );

        // -- Root layout -------------------------------------------------------
        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(0x1a1d21))
            .child(sidebar)
            .child(chat)
    }
}

// ---------------------------------------------------------------------------
// Mock data
// ---------------------------------------------------------------------------

fn mock_channels() -> Vec<Channel> {
    vec![
        Channel {
            id: "C001".into(),
            name: "general".into(),
            is_im: false,
            is_private: false,
            topic: None,
        },
        Channel {
            id: "C002".into(),
            name: "random".into(),
            is_im: false,
            is_private: false,
            topic: None,
        },
        Channel {
            id: "C003".into(),
            name: "engineering".into(),
            is_im: false,
            is_private: false,
            topic: None,
        },
        Channel {
            id: "C004".into(),
            name: "design".into(),
            is_im: false,
            is_private: false,
            topic: None,
        },
    ]
}

fn mock_messages() -> Vec<Vec<Message>> {
    vec![
        // #general
        vec![
            Message {
                ts: "1".into(),
                channel_id: "C001".into(),
                user_id: "U001".into(),
                user_name: "Alice".into(),
                text: "Hey team, quick update on the release".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "9:00 AM".into(),
            },
            Message {
                ts: "2".into(),
                channel_id: "C001".into(),
                user_id: "U002".into(),
                user_name: "Bob".into(),
                text: "Sounds good, what's the timeline?".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "9:02 AM".into(),
            },
            Message {
                ts: "3".into(),
                channel_id: "C001".into(),
                user_id: "U001".into(),
                user_name: "Alice".into(),
                text: "We're targeting Friday. All PRs need to be merged by Thursday EOD."
                    .into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "9:05 AM".into(),
            },
            Message {
                ts: "4".into(),
                channel_id: "C001".into(),
                user_id: "U003".into(),
                user_name: "Charlie".into(),
                text: "I'll have the migration ready by Thursday".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "9:10 AM".into(),
            },
            Message {
                ts: "5".into(),
                channel_id: "C001".into(),
                user_id: "U002".into(),
                user_name: "Bob".into(),
                text: "Perfect. I'll review the PRs tomorrow morning.".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "9:12 AM".into(),
            },
        ],
        // #random
        vec![
            Message {
                ts: "1".into(),
                channel_id: "C002".into(),
                user_id: "U002".into(),
                user_name: "Bob".into(),
                text: "Anyone tried that new coffee place on 5th?".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "10:00 AM".into(),
            },
            Message {
                ts: "2".into(),
                channel_id: "C002".into(),
                user_id: "U003".into(),
                user_name: "Charlie".into(),
                text: "Yes! The cortado is amazing".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "10:05 AM".into(),
            },
            Message {
                ts: "3".into(),
                channel_id: "C002".into(),
                user_id: "U001".into(),
                user_name: "Alice".into(),
                text: "Adding it to my list for this week".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "10:08 AM".into(),
            },
        ],
        // #engineering
        vec![
            Message {
                ts: "1".into(),
                channel_id: "C003".into(),
                user_id: "U001".into(),
                user_name: "Alice".into(),
                text: "PR #142 is ready for review - refactors the auth middleware".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "11:00 AM".into(),
            },
            Message {
                ts: "2".into(),
                channel_id: "C003".into(),
                user_id: "U002".into(),
                user_name: "Bob".into(),
                text: "On it. Any breaking changes?".into(),
                thread_ts: None,
                reply_count: 0,
                timestamp_display: "11:15 AM".into(),
            },
        ],
        // #design
        vec![Message {
            ts: "1".into(),
            channel_id: "C004".into(),
            user_id: "U003".into(),
            user_name: "Charlie".into(),
            text: "New mockups are in Figma. Check the #v2-redesign project".into(),
            thread_ts: None,
            reply_count: 0,
            timestamp_display: "2:00 PM".into(),
        }],
    ]
}
