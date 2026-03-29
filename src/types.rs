use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectedConversation {
    Channel(usize),
    DirectMessage(usize),
}

#[derive(Clone, Debug)]
pub struct DirectMessage {
    pub channel_id: String,
    pub user: User,
    pub is_online: bool,
    pub unread_count: u32,
}

#[derive(Clone, Debug)]
pub struct OpenThread {
    pub parent_message: Message,
    pub replies: Vec<Message>,
    pub channel_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub domain: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub is_im: bool,
    pub is_private: bool,
    pub topic: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub is_bot: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub ts: String,
    pub channel_id: String,
    pub user_id: String,
    pub user_name: String,
    pub text: String,
    pub thread_ts: Option<String>,
    pub reply_count: u32,
    pub timestamp_display: String,
}
