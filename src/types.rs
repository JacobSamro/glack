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

#[derive(Clone, Debug)]
pub struct Reaction {
    pub emoji: String,
    pub count: u32,
    pub reacted_by_me: bool,
}

#[derive(Clone, Debug)]
pub enum AttachmentType {
    Image,
    Video,
    File,
}

#[derive(Clone, Debug)]
pub struct Attachment {
    pub file_name: String,
    pub file_type: AttachmentType,
    pub url: String,
    pub file_size: String,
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
    #[serde(skip)]
    pub reactions: Vec<Reaction>,
    #[serde(skip)]
    pub attachments: Vec<Attachment>,
}
