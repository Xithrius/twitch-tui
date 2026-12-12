use color_eyre::{Result, eyre::ContextCompat};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::error;

use super::TWITCH_API_BASE_URL;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct NewTwitchMessage {
    #[serde(rename = "broadcaster_id")]
    channel_id: String,
    #[serde(rename = "sender_id")]
    user_id: String,
    message: String,
}

impl NewTwitchMessage {
    pub const fn new(broadcaster_id: String, user_id: String, message: String) -> Self {
        Self {
            channel_id: broadcaster_id,
            user_id,
            message,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct TwitchNewMessageResponse {
    message_id: String,
    is_sent: bool,
    drop_reason: Option<TwitchMessageDropReason>,
}

impl TwitchNewMessageResponse {
    pub const fn is_sent(&self) -> bool {
        self.is_sent
    }

    pub const fn dropped(&self) -> bool {
        self.drop_reason.is_some()
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct TwitchMessageDropReason {
    // TODO: Make this an enum, similar to [`subscriptions::Subscription`]
    code: String,
    message: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct TwitchNewMessageResponseList {
    data: Vec<TwitchNewMessageResponse>,
}

/// Sends a message to the respective channel.
///
/// <https://dev.twitch.tv/docs/api/reference/#send-chat-message>
pub async fn send_twitch_message(
    client: &Client,
    new_message: NewTwitchMessage,
) -> Result<TwitchNewMessageResponse> {
    let url = format!("{TWITCH_API_BASE_URL}/chat/messages");

    let response_data = client
        .post(url)
        .json(&new_message)
        .send()
        .await
        .inspect_err(|e| error!("Failed request message send: {:?}", e))?
        .error_for_status()?
        .json::<TwitchNewMessageResponseList>()
        .await?
        .data
        .first()
        .context("Could not get new Twitch message response")?
        .clone();

    Ok(response_data)
}
