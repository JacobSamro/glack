use anyhow::Result;
use slack_morphism::prelude::*;
use std::sync::Arc;

use crate::types::*;

pub struct SlackService {
    client: Arc<SlackClient<SlackClientHyperHttpsConnector>>,
    bot_token: SlackApiToken,
    #[allow(dead_code)]
    app_token: Option<SlackApiToken>,
}

impl SlackService {
    pub fn from_env(_handle: tokio::runtime::Handle) -> Option<Self> {
        let bot_token_str = std::env::var("SLACK_BOT_TOKEN").ok()?;
        let app_token_str = std::env::var("SLACK_APP_TOKEN").ok();

        let connector = SlackClientHyperConnector::new().ok()?;
        let client = SlackClient::new(connector);

        log::info!(
            "Slack client initialized (token: {}...)",
            &bot_token_str[..12.min(bot_token_str.len())]
        );

        Some(Self {
            client: Arc::new(client),
            bot_token: SlackApiToken::new(bot_token_str.into()),
            app_token: app_token_str.map(|t| SlackApiToken::new(t.into())),
        })
    }

    pub async fn fetch_channels(&self) -> Result<Vec<Channel>> {
        let session = self.client.open_session(&self.bot_token);
        let req = SlackApiConversationsListRequest::new()
            .with_limit(200)
            .with_exclude_archived(true)
            .with_types(vec![
                SlackConversationType::Public,
                SlackConversationType::Private,
            ]);
        let resp = session.conversations_list(&req).await?;
        Ok(resp.channels.into_iter().map(channel_from_slack).collect())
    }

    pub async fn fetch_ims(&self) -> Result<Vec<Channel>> {
        let session = self.client.open_session(&self.bot_token);
        let req = SlackApiConversationsListRequest::new()
            .with_limit(200)
            .with_types(vec![
                SlackConversationType::Im,
                SlackConversationType::Mpim,
            ]);
        let resp = session.conversations_list(&req).await?;
        Ok(resp.channels.into_iter().map(channel_from_slack).collect())
    }

    pub async fn fetch_users(&self) -> Result<Vec<User>> {
        let session = self.client.open_session(&self.bot_token);
        let req = SlackApiUsersListRequest::new().with_limit(200);
        let resp = session.users_list(&req).await?;
        Ok(resp.members.into_iter().map(user_from_slack).collect())
    }

    pub async fn fetch_messages(&self, channel_id: &str, limit: u16) -> Result<Vec<Message>> {
        let session = self.client.open_session(&self.bot_token);
        let req = SlackApiConversationsHistoryRequest::new()
            .with_channel(channel_id.into())
            .with_limit(limit);
        let resp = session.conversations_history(&req).await?;
        let mut msgs: Vec<Message> = resp
            .messages
            .into_iter()
            .map(|m| message_from_slack(m, channel_id))
            .collect();
        msgs.reverse();
        Ok(msgs)
    }

    pub async fn send_message(
        &self,
        channel_id: &str,
        text: &str,
        thread_ts: Option<&str>,
    ) -> Result<String> {
        let session = self.client.open_session(&self.bot_token);
        let content = SlackMessageContent::new().with_text(text.into());
        let mut req = SlackApiChatPostMessageRequest::new(channel_id.into(), content);
        if let Some(ts) = thread_ts {
            req = req.with_thread_ts(ts.into());
        }
        let resp = session.chat_post_message(&req).await?;
        Ok(resp.ts.to_string())
    }
}

// -- Conversions --------------------------------------------------------------

fn channel_from_slack(ch: SlackChannelInfo) -> Channel {
    Channel {
        id: ch.id.to_string(),
        name: ch.name.unwrap_or_default(),
        is_im: ch.flags.is_im.unwrap_or(false),
        is_private: ch.flags.is_private.unwrap_or(false),
        topic: ch.topic.map(|t| t.value),
    }
}

fn user_from_slack(u: SlackUser) -> User {
    let profile = u.profile.as_ref();
    let avatar_url = profile
        .and_then(|p| p.icon.as_ref())
        .and_then(|icon| icon.images.as_ref())
        .and_then(|imgs| imgs.resolutions.first())
        .map(|(_, url)| url.clone());

    User {
        id: u.id.to_string(),
        name: u.name.clone().unwrap_or_default(),
        display_name: profile
            .and_then(|p| p.display_name.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| profile.and_then(|p| p.real_name.clone()))
            .or(u.real_name.clone())
            .unwrap_or_else(|| u.name.unwrap_or_default()),
        avatar_url,
        is_bot: u.flags.is_bot.unwrap_or(false),
    }
}

fn message_from_slack(msg: SlackHistoryMessage, channel_id: &str) -> Message {
    let user_id = msg.sender.user.map(|u| u.to_string()).unwrap_or_default();
    let user_name = msg.sender.username.clone().unwrap_or_else(|| user_id.clone());
    let ts_str = msg.origin.ts.to_string();
    let text = msg.content.text.unwrap_or_default();
    let thread_ts = msg.origin.thread_ts.map(|t| t.to_string());
    let reply_count = msg.parent.reply_count.unwrap_or(0) as u32;

    let reactions = msg
        .content
        .reactions
        .unwrap_or_default()
        .into_iter()
        .map(|r| Reaction {
            emoji: r.name.0.clone(),
            count: r.count as u32,
            reacted_by_me: false,
        })
        .collect();

    let attachments = msg
        .content
        .files
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| {
            let name = f.name.clone().or_else(|| f.title.clone()).unwrap_or_default();
            if name.is_empty() {
                return None;
            }
            let ft_str = f.filetype.as_ref().map(|ft| ft.0.as_str()).unwrap_or("");
            let file_type = match ft_str {
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => AttachmentType::Image,
                "mp4" | "mov" | "avi" | "webm" | "mkv" => AttachmentType::Video,
                _ => AttachmentType::File,
            };
            Some(Attachment {
                file_name: name,
                file_type,
                url: f.url_private.map(|u| u.to_string()).unwrap_or_default(),
                file_size: String::new(),
            })
        })
        .collect();

    Message {
        ts: ts_str.clone(),
        channel_id: channel_id.to_string(),
        user_id,
        user_name,
        text,
        thread_ts,
        reply_count,
        timestamp_display: format_slack_ts(&ts_str),
        reactions,
        attachments,
    }
}

fn format_slack_ts(ts: &str) -> String {
    let secs: f64 = ts.parse().unwrap_or(0.0);
    match chrono::DateTime::from_timestamp(secs as i64, 0) {
        Some(dt) => {
            let local = dt.with_timezone(&chrono::Local);
            local.format("%-I:%M %p").to_string()
        }
        None => ts.to_string(),
    }
}
