use gpui::*;
use gpui_component::input::Input;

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
            .mx(px(20.))
            .mb_4()
            .p_1()
            .rounded_lg()
            .border_1()
            .border_color(rgb(0x565856))
            .bg(rgb(0x222529))
            .child(Input::new(entity).appearance(false))
    }
}
