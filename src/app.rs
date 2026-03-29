use gpui::*;
use gpui_component::input::InputState;

use crate::mock;
use crate::types::*;

pub struct Glack {
    pub(crate) channels: Vec<Channel>,
    pub(crate) direct_messages: Vec<DirectMessage>,
    pub(crate) messages: Vec<Vec<Message>>,
    pub(crate) dm_messages: Vec<Vec<Message>>,
    pub(crate) selected: SelectedConversation,
    pub(crate) open_thread: Option<OpenThread>,
    pub(crate) hovered_message: Option<usize>,
    pub(crate) chat_input: Entity<InputState>,
    pub(crate) thread_input: Entity<InputState>,
}

impl Glack {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let chat_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Message #general")
        });
        let thread_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Reply...")
        });

        Self {
            channels: mock::mock_channels(),
            direct_messages: mock::mock_direct_messages(),
            messages: mock::mock_messages(),
            dm_messages: mock::mock_dm_messages(),
            selected: SelectedConversation::Channel(0),
            open_thread: None,
            hovered_message: None,
            chat_input,
            thread_input,
        }
    }

    pub(crate) fn current_channel_name(&self) -> String {
        match &self.selected {
            SelectedConversation::Channel(i) => format!("# {}", self.channels[*i].name),
            SelectedConversation::DirectMessage(i) => {
                self.direct_messages[*i].user.display_name.clone()
            }
        }
    }

    pub(crate) fn current_messages(&self) -> &[Message] {
        match &self.selected {
            SelectedConversation::Channel(i) => &self.messages[*i],
            SelectedConversation::DirectMessage(i) => &self.dm_messages[*i],
        }
    }

    pub(crate) fn open_thread_for(&mut self, msg_idx: usize) {
        let parent = self.current_messages().get(msg_idx).cloned();
        if let Some(parent) = parent {
            let channel_name = self.current_channel_name();
            self.open_thread = Some(OpenThread {
                replies: mock::mock_thread_replies(&parent.ts),
                parent_message: parent,
                channel_name,
            });
        }
    }

    pub(crate) fn close_thread(&mut self) {
        self.open_thread = None;
    }

    pub(crate) fn toggle_reaction(&mut self, msg_idx: usize, emoji: &str) {
        let msgs = match &mut self.selected {
            SelectedConversation::Channel(i) => &mut self.messages[*i],
            SelectedConversation::DirectMessage(i) => &mut self.dm_messages[*i],
        };
        if let Some(msg) = msgs.get_mut(msg_idx) {
            if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
                r.reacted_by_me = !r.reacted_by_me;
                if r.reacted_by_me {
                    r.count += 1;
                } else {
                    r.count = r.count.saturating_sub(1);
                }
            } else {
                msg.reactions.push(Reaction {
                    emoji: emoji.to_string(),
                    count: 1,
                    reacted_by_me: true,
                });
            }
        }
    }

    pub(crate) fn update_chat_placeholder(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        // Placeholder update requires VisualContext; will wire up later
    }
}

impl Render for Glack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = self.render_sidebar(window, cx);
        let chat = self.render_chat_panel(window, cx);

        let mut root = div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(0x1a1d21))
            .child(sidebar)
            .child(chat);

        if self.open_thread.is_some() {
            root = root.child(self.render_thread_panel(window, cx));
        }

        root
    }
}
