use gpui::*;
use gpui_component::menu::{ContextMenuExt, PopupMenuItem};
use gpui_component::{Icon, IconName, Sizable};

use crate::app::Glack;
use crate::types::{AttachmentType, Message};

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

        // -- Hover action bar --------------------------------------------------
        let hover_bar = if is_hovered {
            Some(
                div()
                    .absolute()
                    .top(px(-12.))
                    .right(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x3f3244))
                    .bg(rgb(0x222529))
                    .shadow_sm()
                    .px(px(2.))
                    .py(px(2.))
                    // Smiley quick-react
                    .child(hover_btn(
                        &format!("react-smile-{msg_idx}"),
                        "😀",
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.toggle_reaction(msg_idx, "😀");
                            cx.notify();
                        }),
                    ))
                    // Thumbs-up quick-react
                    .child(hover_btn(
                        &format!("react-thumb-{msg_idx}"),
                        "👍",
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.toggle_reaction(msg_idx, "👍");
                            cx.notify();
                        }),
                    ))
                    // Reply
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
                    )
                    // More (ellipsis)
                    .child(
                        div()
                            .id(SharedString::from(format!("more-btn-{msg_idx}")))
                            .cursor_pointer()
                            .p_1()
                            .rounded_sm()
                            .hover(|s: StyleRefinement| s.bg(rgb(0x3a3d42)))
                            .child(
                                Icon::new(IconName::Ellipsis)
                                    .with_size(gpui_component::Size::XSmall)
                                    .text_color(rgb(0xbcabbc)),
                            ),
                    ),
            )
        } else {
            None
        };

        // -- Reactions row -----------------------------------------------------
        let reactions_row = if !msg.reactions.is_empty() {
            let pills: Vec<_> = msg
                .reactions
                .iter()
                .enumerate()
                .map(|(ri, r)| {
                    let emoji = r.emoji.clone();
                    let is_mine = r.reacted_by_me;
                    div()
                        .id(SharedString::from(format!("reaction-{msg_idx}-{ri}")))
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py(px(2.))
                        .rounded_full()
                        .border_1()
                        .border_color(if is_mine { rgb(0x1d9bd1) } else { rgb(0x3f3244) })
                        .bg(if is_mine { rgb(0x1b3a4b) } else { rgb(0x27292d) })
                        .cursor_pointer()
                        .text_xs()
                        .hover(|s: StyleRefinement| s.bg(rgb(0x333639)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.toggle_reaction(msg_idx, &emoji);
                            cx.notify();
                        }))
                        .child(r.emoji.clone())
                        .child(
                            div()
                                .text_color(rgb(0xd1d2d3))
                                .child(format!("{}", r.count)),
                        )
                })
                .collect();

            Some(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .pt_1()
                    .children(pills)
                    .child(
                        div()
                            .id(SharedString::from(format!("add-react-{msg_idx}")))
                            .px_2()
                            .py(px(2.))
                            .rounded_full()
                            .bg(rgb(0x27292d))
                            .border_1()
                            .border_color(rgb(0x3f3244))
                            .cursor_pointer()
                            .text_xs()
                            .text_color(rgb(0x8b8589))
                            .hover(|s: StyleRefinement| s.bg(rgb(0x333639)))
                            .child("+"),
                    ),
            )
        } else {
            None
        };

        // -- Attachments -------------------------------------------------------
        let attachment_els: Vec<_> = msg
            .attachments
            .iter()
            .enumerate()
            .map(|(_ai, att)| render_attachment(att))
            .collect();

        // -- Reply indicator ---------------------------------------------------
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

        // -- Assemble message row with context menu ----------------------------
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
                    // Name + timestamp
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
                    // Message text
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xd1d2d3))
                            .child(msg.text.clone()),
                    )
                    // Attachments
                    .children(attachment_els)
                    // Reactions
                    .children(reactions_row)
                    // Reply indicator
                    .children(reply_indicator),
            )
            // Hover bar
            .children(hover_bar)
            // Context menu (right-click)
            .context_menu(|menu, _, _| {
                menu.item(PopupMenuItem::new("Copy text").icon(IconName::Copy))
                    .item(PopupMenuItem::new("Reply in thread").icon(IconName::Undo2))
                    .item(PopupMenuItem::separator())
                    .item(PopupMenuItem::new("Pin message").icon(IconName::Star))
                    .item(PopupMenuItem::new("Bookmark").icon(IconName::BookOpen))
                    .item(PopupMenuItem::separator())
                    .item(PopupMenuItem::new("Delete message").icon(IconName::Delete))
            })
    }
}

// -- Helpers -------------------------------------------------------------------

fn hover_btn(
    id: &str,
    label: &str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(SharedString::from(id.to_string()))
        .cursor_pointer()
        .p_1()
        .rounded_sm()
        .text_sm()
        .hover(|s: StyleRefinement| s.bg(rgb(0x3a3d42)))
        .on_click(on_click)
        .child(label.to_string())
}

fn render_attachment(att: &crate::types::Attachment) -> Div {
    match att.file_type {
        AttachmentType::Image => div()
            .flex()
            .flex_col()
            .gap_1()
            .pt_1()
            .child(
                div()
                    .w(px(360.))
                    .h(px(200.))
                    .rounded_lg()
                    .bg(rgb(0x2d2d3d))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_2xl()
                            .text_color(rgb(0x616061))
                            .child("🖼"),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x616061))
                    .child(format!("{} · {}", att.file_name, att.file_size)),
            ),
        AttachmentType::Video => div()
            .flex()
            .flex_col()
            .gap_1()
            .pt_1()
            .child(
                div()
                    .w(px(360.))
                    .h(px(200.))
                    .rounded_lg()
                    .bg(rgb(0x2d2d3d))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .w(px(48.))
                            .h(px(48.))
                            .rounded_full()
                            .bg(rgba(0x00000088))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_xl()
                                    .text_color(rgb(0xffffff))
                                    .child("▶"),
                            ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x616061))
                    .child(format!("{} · {}", att.file_name, att.file_size)),
            ),
        AttachmentType::File => div()
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x3f3244))
            .bg(rgb(0x222529))
            .mt_1()
            .max_w(px(300.))
            .child(
                Icon::new(IconName::File)
                    .with_size(gpui_component::Size::Medium)
                    .text_color(rgb(0x1d9bd1)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xd1d2d3))
                            .child(att.file_name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x616061))
                            .child(att.file_size.clone()),
                    ),
            ),
    }
}

pub(crate) fn avatar_color_for_user(user_id: &str) -> Hsla {
    let colors = [
        rgb(0x4a154b),
        rgb(0x1264a3),
        rgb(0x2bac76),
        rgb(0xe01e5a),
        rgb(0xecb22e),
        rgb(0x36c5f0),
    ];
    let hash = user_id
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_add(b as usize));
    colors[hash % colors.len()].into()
}
