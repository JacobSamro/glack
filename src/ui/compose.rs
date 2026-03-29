use gpui::*;
use gpui_component::input::Input;
use gpui_component::{Icon, IconName, Sizable};

use crate::app::Glack;

pub(crate) enum ComposeTarget {
    Chat,
    Thread,
}

impl Glack {
    pub(crate) fn render_compose(
        &self,
        target: ComposeTarget,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = match target {
            ComposeTarget::Chat => &self.chat_input,
            ComposeTarget::Thread => &self.thread_input,
        };

        div()
            .flex()
            .items_center()
            .gap_1()
            .mx(px(20.))
            .mb_4()
            .p_1()
            .rounded_lg()
            .border_1()
            .border_color(rgb(0x565856))
            .bg(rgb(0x222529))
            // Attach button
            .child(
                div()
                    .id("attach-btn")
                    .cursor_pointer()
                    .p_1()
                    .rounded_sm()
                    .hover(|s: StyleRefinement| s.bg(rgb(0x3a3d42)))
                    .child(
                        Icon::new(IconName::Plus)
                            .with_size(gpui_component::Size::Small)
                            .text_color(rgb(0x8b8589)),
                    ),
            )
            // Input
            .child(Input::new(entity).appearance(false))
    }
}
