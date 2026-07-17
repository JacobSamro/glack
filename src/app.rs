use gpui::*;
use gpui::prelude::*;
use gpui_component::input::InputState;
use std::collections::HashMap;
use std::sync::Arc;

use crate::actions::*;
use crate::mock;
use crate::slack::SlackService;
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
    pub(crate) slack: Option<Arc<SlackService>>,
    pub(crate) tokio_handle: tokio::runtime::Handle,
    pub(crate) user_cache: HashMap<String, User>,
    pub(crate) loading: bool,
    pub(crate) show_quick_switcher: bool,
    pub(crate) switcher_query: String,
    pub(crate) switcher_selected: usize,
}

impl Glack {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        tokio_handle: tokio::runtime::Handle,
    ) -> Self {
        let chat_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Message #general")
        });
        let thread_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Reply...")
        });

        let slack = SlackService::from_env(tokio_handle.clone()).map(Arc::new);
        let use_mock = slack.is_none();

        let mut this = Self {
            channels: if use_mock { mock::mock_channels() } else { vec![] },
            direct_messages: if use_mock { mock::mock_direct_messages() } else { vec![] },
            messages: if use_mock { mock::mock_messages() } else { vec![] },
            dm_messages: if use_mock { mock::mock_dm_messages() } else { vec![] },
            selected: SelectedConversation::Channel(0),
            open_thread: None,
            hovered_message: None,
            chat_input,
            thread_input,
            slack,
            tokio_handle,
            user_cache: HashMap::new(),
            loading: !use_mock,
            show_quick_switcher: false,
            switcher_query: String::new(),
            switcher_selected: 0,
        };

        if !use_mock {
            this.spawn_initial_sync(cx);
        }

        this
    }

    fn spawn_initial_sync(&self, cx: &mut Context<Self>) {
        let slack = self.slack.clone().unwrap();
        let handle = self.tokio_handle.clone();

        cx.spawn(async move |entity, mut cx| {
            // Fetch users first (for name resolution)
            let users = match handle.spawn({
                let slack = slack.clone();
                async move { slack.fetch_users().await }
            }).await {
                Ok(Ok(u)) => u,
                Ok(Err(e)) => { log::error!("Failed to fetch users: {e}"); vec![] }
                Err(e) => { log::error!("Task join error: {e}"); vec![] }
            };

            let user_cache: HashMap<String, User> = users
                .iter()
                .map(|u| (u.id.clone(), u.clone()))
                .collect();

            // Fetch channels
            let channels = match handle.spawn({
                let slack = slack.clone();
                async move { slack.fetch_channels().await }
            }).await {
                Ok(Ok(c)) => c,
                Ok(Err(e)) => { log::error!("Failed to fetch channels: {e}"); vec![] }
                Err(e) => { log::error!("Task join error: {e}"); vec![] }
            };

            // Fetch IMs for DMs
            let ims = match handle.spawn({
                let slack = slack.clone();
                async move { slack.fetch_ims().await }
            }).await {
                Ok(Ok(c)) => c,
                Ok(Err(e)) => { log::error!("Failed to fetch IMs: {e}"); vec![] }
                Err(e) => { log::error!("Task join error: {e}"); vec![] }
            };

            // Build DM list from IMs
            let dms: Vec<DirectMessage> = ims
                .iter()
                .filter_map(|im| {
                    // IM channel name is often the user ID
                    let uid = &im.name;
                    let user = user_cache.get(uid).cloned().unwrap_or(User {
                        id: uid.clone(),
                        name: uid.clone(),
                        display_name: uid.clone(),
                        avatar_url: None,
                        is_bot: false,
                    });
                    Some(DirectMessage {
                        channel_id: im.id.clone(),
                        user,
                        is_online: false,
                        unread_count: 0,
                    })
                })
                .collect();

            let ch_count = channels.len();
            let dm_count = dms.len();

            // Update state with channels
            let _ = cx.update(|cx| {
                if let Some(e) = entity.upgrade() {
                    e.update(cx, |this, cx| {
                        this.user_cache = user_cache;
                        this.channels = channels;
                        this.direct_messages = dms;
                        this.messages = vec![vec![]; ch_count];
                        this.dm_messages = vec![vec![]; dm_count];
                        this.selected = SelectedConversation::Channel(0);
                        this.loading = false;
                        cx.notify();
                    });
                }
            });

            // Fetch messages for first channel
            if ch_count > 0 {
                let first_ch_id = cx.update(|cx| {
                    entity.upgrade().map(|e| e.read(cx).channels[0].id.clone())
                }).ok().flatten();

                if let Some(ch_id) = first_ch_id {
                    let msgs = match handle.spawn({
                        let slack = slack.clone();
                        let ch_id = ch_id.clone();
                        async move { slack.fetch_messages(&ch_id, 50).await }
                    }).await {
                        Ok(Ok(m)) => m,
                        Ok(Err(e)) => { log::error!("Failed to fetch messages: {e}"); vec![] }
                        Err(e) => { log::error!("Task join error: {e}"); vec![] }
                    };

                    let _ = cx.update(|cx| {
                        if let Some(e) = entity.upgrade() {
                            e.update(cx, |this, cx| {
                                // Resolve user names from cache
                                let resolved: Vec<Message> = msgs.into_iter().map(|mut m| {
                                    if let Some(user) = this.user_cache.get(&m.user_id) {
                                        m.user_name = user.display_name.clone();
                                    }
                                    m
                                }).collect();
                                if !this.messages.is_empty() {
                                    this.messages[0] = resolved;
                                }
                                cx.notify();
                            });
                        }
                    });
                }
            }
        })
        .detach();
    }

    pub(crate) fn select_conversation(
        &mut self,
        conv: SelectedConversation,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = conv.clone();
        self.open_thread = None;
        self.hovered_message = None;

        // Fetch messages if needed
        let (idx, messages_vec, channel_id) = match &conv {
            SelectedConversation::Channel(i) => {
                let i = *i;
                if i >= self.channels.len() { return; }
                (i, &self.messages, self.channels[i].id.clone())
            }
            SelectedConversation::DirectMessage(i) => {
                let i = *i;
                if i >= self.direct_messages.len() { return; }
                (i, &self.dm_messages, self.direct_messages[i].channel_id.clone())
            }
        };

        let need_fetch = self.slack.is_some() && (idx >= messages_vec.len() || messages_vec[idx].is_empty());

        cx.notify();

        if need_fetch {
            let slack = self.slack.clone().unwrap();
            let handle = self.tokio_handle.clone();
            let is_dm = matches!(conv, SelectedConversation::DirectMessage(_));

            cx.spawn(async move |entity, mut cx| {
                let msgs = match handle.spawn({
                    let slack = slack.clone();
                    let ch = channel_id.clone();
                    async move { slack.fetch_messages(&ch, 50).await }
                }).await {
                    Ok(Ok(m)) => m,
                    Ok(Err(e)) => { log::error!("Failed to fetch messages for {channel_id}: {e}"); vec![] }
                    Err(e) => { log::error!("Task join error: {e}"); vec![] }
                };

                let _ = cx.update(|cx| {
                    if let Some(e) = entity.upgrade() {
                        e.update(cx, |this, cx| {
                            let resolved: Vec<Message> = msgs.into_iter().map(|mut m| {
                                if let Some(user) = this.user_cache.get(&m.user_id) {
                                    m.user_name = user.display_name.clone();
                                }
                                m
                            }).collect();

                            let store = if is_dm { &mut this.dm_messages } else { &mut this.messages };
                            // Ensure vec is large enough
                            while store.len() <= idx {
                                store.push(vec![]);
                            }
                            store[idx] = resolved;
                            cx.notify();
                        });
                    }
                });
            }).detach();
        }
    }

    pub(crate) fn current_channel_name(&self) -> String {
        match &self.selected {
            SelectedConversation::Channel(i) => {
                self.channels.get(*i).map(|c| format!("# {}", c.name)).unwrap_or_default()
            }
            SelectedConversation::DirectMessage(i) => {
                self.direct_messages.get(*i).map(|d| d.user.display_name.clone()).unwrap_or_default()
            }
        }
    }

    pub(crate) fn current_channel_id(&self) -> Option<String> {
        match &self.selected {
            SelectedConversation::Channel(i) => self.channels.get(*i).map(|c| c.id.clone()),
            SelectedConversation::DirectMessage(i) => self.direct_messages.get(*i).map(|d| d.channel_id.clone()),
        }
    }

    pub(crate) fn current_messages(&self) -> &[Message] {
        match &self.selected {
            SelectedConversation::Channel(i) => {
                self.messages.get(*i).map(|v| v.as_slice()).unwrap_or(&[])
            }
            SelectedConversation::DirectMessage(i) => {
                self.dm_messages.get(*i).map(|v| v.as_slice()).unwrap_or(&[])
            }
        }
    }

    pub(crate) fn open_thread_for(&mut self, msg_idx: usize) {
        let parent = self.current_messages().get(msg_idx).cloned();
        if let Some(parent) = parent {
            let channel_name = self.current_channel_name();
            // For real Slack, we'd fetch replies here. For now use mock.
            let replies = if self.slack.is_some() {
                vec![] // TODO: spawn async fetch_replies
            } else {
                mock::mock_thread_replies(&parent.ts)
            };
            self.open_thread = Some(OpenThread {
                replies,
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
            SelectedConversation::Channel(i) => self.messages.get_mut(*i),
            SelectedConversation::DirectMessage(i) => self.dm_messages.get_mut(*i),
        };
        if let Some(msgs) = msgs {
            if let Some(msg) = msgs.get_mut(msg_idx) {
                if let Some(r) = msg.reactions.iter_mut().find(|r| r.emoji == emoji) {
                    r.reacted_by_me = !r.reacted_by_me;
                    if r.reacted_by_me { r.count += 1; } else { r.count = r.count.saturating_sub(1); }
                } else {
                    msg.reactions.push(Reaction { emoji: emoji.to_string(), count: 1, reacted_by_me: true });
                }
            }
        }
    }

    pub(crate) fn send_current_message(&mut self, text: String, cx: &mut Context<Self>) {
        if text.trim().is_empty() { return; }
        let channel_id = match self.current_channel_id() {
            Some(id) => id,
            None => return,
        };

        if let Some(slack) = &self.slack {
            let slack = slack.clone();
            let handle = self.tokio_handle.clone();
            let ch = channel_id.clone();
            let txt = text.clone();

            cx.spawn(async move |_entity, _cx| {
                match handle.spawn(async move {
                    slack.send_message(&ch, &txt, None).await
                }).await {
                    Ok(Ok(_ts)) => log::info!("Message sent"),
                    Ok(Err(e)) => log::error!("Failed to send message: {e}"),
                    Err(e) => log::error!("Task join error: {e}"),
                }
            }).detach();
        }

        // Optimistic local append
        let now = chrono::Local::now();
        let msg = Message {
            ts: now.timestamp().to_string(),
            channel_id,
            user_id: "me".into(),
            user_name: "You".into(),
            text,
            thread_ts: None,
            reply_count: 0,
            timestamp_display: now.format("%-I:%M %p").to_string(),
            reactions: vec![],
            attachments: vec![],
        };

        match &self.selected {
            SelectedConversation::Channel(i) => {
                if let Some(msgs) = self.messages.get_mut(*i) {
                    msgs.push(msg);
                }
            }
            SelectedConversation::DirectMessage(i) => {
                if let Some(msgs) = self.dm_messages.get_mut(*i) {
                    msgs.push(msg);
                }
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
        if self.loading {
            return div()
                .size_full()
                .bg(rgb(0x1a1d21))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_color(rgb(0xd1d2d3))
                        .text_lg()
                        .child("Loading workspace..."),
                )
                .into_any_element();
        }

        let sidebar = self.render_sidebar(window, cx);
        let chat = self.render_chat_panel(window, cx);

        let mut root = div()
            .key_context("Glack")
            .on_action(cx.listener(|this, _: &QuickSwitcher, _, cx| {
                this.show_quick_switcher = !this.show_quick_switcher;
                this.switcher_query.clear();
                this.switcher_selected = 0;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &NextChannel, window, cx| {
                let max = this.channels.len() + this.direct_messages.len();
                if max == 0 { return; }
                let next = match &this.selected {
                    SelectedConversation::Channel(i) => {
                        if i + 1 < this.channels.len() {
                            SelectedConversation::Channel(i + 1)
                        } else if !this.direct_messages.is_empty() {
                            SelectedConversation::DirectMessage(0)
                        } else {
                            SelectedConversation::Channel(0)
                        }
                    }
                    SelectedConversation::DirectMessage(i) => {
                        if i + 1 < this.direct_messages.len() {
                            SelectedConversation::DirectMessage(i + 1)
                        } else {
                            SelectedConversation::Channel(0)
                        }
                    }
                };
                this.select_conversation(next, window, cx);
            }))
            .on_action(cx.listener(|this, _: &PrevChannel, window, cx| {
                let prev = match &this.selected {
                    SelectedConversation::Channel(i) => {
                        if *i > 0 {
                            SelectedConversation::Channel(i - 1)
                        } else if !this.direct_messages.is_empty() {
                            SelectedConversation::DirectMessage(this.direct_messages.len() - 1)
                        } else {
                            SelectedConversation::Channel(this.channels.len().saturating_sub(1))
                        }
                    }
                    SelectedConversation::DirectMessage(i) => {
                        if *i > 0 {
                            SelectedConversation::DirectMessage(i - 1)
                        } else if !this.channels.is_empty() {
                            SelectedConversation::Channel(this.channels.len() - 1)
                        } else {
                            SelectedConversation::DirectMessage(0)
                        }
                    }
                };
                this.select_conversation(prev, window, cx);
            }))
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(0x1a1d21))
            .child(sidebar)
            .child(chat);

        if self.open_thread.is_some() {
            root = root.child(self.render_thread_panel(window, cx));
        }

        if self.show_quick_switcher {
            root = root.child(self.render_quick_switcher(window, cx));
        }

        root.into_any_element()
    }
}
