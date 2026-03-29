use gpui::*;
use gpui::prelude::*;
use gpui_component::badge::Badge;

use crate::app::Glack;
use crate::types::SelectedConversation;
use crate::ui::message_row::avatar_color_for_user;

impl Glack {
    pub(crate) fn render_sidebar(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected.clone();

        // Channel items
        let channels: Vec<_> = self
            .channels
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let is_sel = selected == SelectedConversation::Channel(i);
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
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.selected = SelectedConversation::Channel(i);
                        this.open_thread = None;
                        this.hovered_message = None;
                        this.update_chat_placeholder(window, cx);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(if is_sel { rgb(0xffffff) } else { rgb(0xbcabbc) })
                            .child(format!("# {}", ch.name)),
                    )
            })
            .collect();

        // DM items
        let dms: Vec<_> = self
            .direct_messages
            .iter()
            .enumerate()
            .map(|(i, dm)| {
                let is_sel = selected == SelectedConversation::DirectMessage(i);
                let initial = dm.user.display_name.chars().next().unwrap_or('?').to_string();
                let color = avatar_color_for_user(&dm.user.id);
                let unread = dm.unread_count;

                let row = div()
                    .id(SharedString::from(format!("dm-{i}")))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py(px(5.))
                    .mx_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_sel, |d: Stateful<Div>| d.bg(rgb(0x1264a3)))
                    .when(!is_sel, |d: Stateful<Div>| {
                        d.hover(|s: StyleRefinement| s.bg(rgb(0x27292d)))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.selected = SelectedConversation::DirectMessage(i);
                        this.open_thread = None;
                        this.hovered_message = None;
                        this.update_chat_placeholder(window, cx);
                        cx.notify();
                    }))
                    // Avatar
                    .child(
                        div()
                            .flex_none()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded_full()
                            .bg(color)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .text_xs()
                            .child(initial),
                    )
                    // Online dot + name
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .flex_1()
                            .child(
                                div()
                                    .w(px(8.))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(if dm.is_online {
                                        rgb(0x2bac76)
                                    } else {
                                        rgb(0x616061)
                                    }),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(if is_sel {
                                        rgb(0xffffff)
                                    } else {
                                        rgb(0xbcabbc)
                                    })
                                    .child(dm.user.display_name.clone()),
                            ),
                    )
                    // Unread badge
                    .when(unread > 0, |d: Stateful<Div>| {
                        d.child(Badge::new().count(unread as usize).color(rgb(0xcd2553)))
                    });

                row
            })
            .collect();

        div()
            .flex()
            .flex_col()
            .w(px(260.))
            .h_full()
            .bg(rgb(0x19171d))
            .border_r_1()
            .border_color(rgb(0x3f3244))
            // Workspace header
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
            // Channels section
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
                    .children(channels),
            )
            // Direct Messages section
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
                            .child("Direct Messages"),
                    )
                    .children(dms),
            )
    }
}
