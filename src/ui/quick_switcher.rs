use gpui::*;
use gpui::prelude::*;

use crate::app::Glack;
use crate::types::SelectedConversation;

impl Glack {
    pub(crate) fn render_quick_switcher(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let query = self.switcher_query.clone();
        let query_lower = query.to_lowercase();

        // Filter channels and DMs by query
        let mut results: Vec<(String, String, SelectedConversation)> = Vec::new();

        for (i, ch) in self.channels.iter().enumerate() {
            if query_lower.is_empty() || ch.name.to_lowercase().contains(&query_lower) {
                results.push((format!("# {}", ch.name), ch.id.clone(), SelectedConversation::Channel(i)));
            }
        }
        for (i, dm) in self.direct_messages.iter().enumerate() {
            if query_lower.is_empty() || dm.user.display_name.to_lowercase().contains(&query_lower) {
                results.push((dm.user.display_name.clone(), dm.channel_id.clone(), SelectedConversation::DirectMessage(i)));
            }
        }

        let result_items: Vec<_> = results
            .into_iter()
            .enumerate()
            .map(|(idx, (label, _id, conv))| {
                let is_selected = idx == self.switcher_selected;
                div()
                    .id(SharedString::from(format!("sw-{idx}")))
                    .flex()
                    .items_center()
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .rounded_md()
                    .when(is_selected, |d: Stateful<Div>| d.bg(rgb(0x1264a3)))
                    .when(!is_selected, |d: Stateful<Div>| {
                        d.hover(|s: StyleRefinement| s.bg(rgb(0x27292d)))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.show_quick_switcher = false;
                        this.select_conversation(conv.clone(), window, cx);
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(if is_selected { rgb(0xffffff) } else { rgb(0xd1d2d3) })
                            .child(label),
                    )
            })
            .collect();

        // Overlay
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .justify_center()
            .pt(px(80.))
            .child(
                // Backdrop
                div()
                    .absolute()
                    .size_full()
                    .bg(rgba(0x00000088))
                    .id("switcher-backdrop")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.show_quick_switcher = false;
                        cx.notify();
                    })),
            )
            .child(
                // Modal
                div()
                    .w(px(500.))
                    .max_h(px(400.))
                    .rounded_lg()
                    .bg(rgb(0x1a1d21))
                    .border_1()
                    .border_color(rgb(0x3f3244))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    // Search input
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x3f3244))
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xd1d2d3))
                                    .child(if query.is_empty() {
                                        "Switch to...".to_string()
                                    } else {
                                        query.clone()
                                    }),
                            ),
                    )
                    // Results
                    .child(
                        div()
                            .id("switcher-results")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_y_scroll()
                            .p_1()
                            .children(result_items),
                    ),
            )
    }
}
