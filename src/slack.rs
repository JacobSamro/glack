use anyhow::Result;
use crate::types::{Channel, Message};

pub struct SlackClient {
    #[allow(dead_code)]
    bot_token: String,
    #[allow(dead_code)]
    app_token: Option<String>,
    #[allow(dead_code)]
    handle: tokio::runtime::Handle,
}

impl SlackClient {
    pub fn new(
        bot_token: String,
        app_token: Option<String>,
        handle: tokio::runtime::Handle,
    ) -> Self {
        Self {
            bot_token,
            app_token,
            handle,
        }
    }

    pub async fn fetch_channels(&self) -> Result<Vec<Channel>> {
        // TODO: implement with slack-morphism
        Ok(vec![])
    }

    pub async fn fetch_messages(&self, _channel_id: &str) -> Result<Vec<Message>> {
        // TODO: implement with slack-morphism
        Ok(vec![])
    }

    pub async fn send_message(&self, _channel_id: &str, _text: &str) -> Result<()> {
        // TODO: implement with slack-morphism
        Ok(())
    }
}
