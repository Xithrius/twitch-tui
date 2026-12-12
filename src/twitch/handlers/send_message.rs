use color_eyre::{Result, eyre::ContextCompat};
use tracing::{debug, error};

use super::super::oauth::TwitchOauth;
use crate::twitch::{
    api::messages::{NewTwitchMessage, send_twitch_message},
    context::TwitchWebsocketContext,
};

/// Handles the user wanting to send a message from the terminal to the WebSocket server
pub async fn handle_send_message(context: &TwitchWebsocketContext, message: String) -> Result<()> {
    let twitch_client = context
        .twitch_client()
        .context("Twitch client could not be found when sending message")?;

    let channel_id = context
        .channel_id()
        .context("Channel ID could not be found when sending message")?;

    let user_id = context
        .oauth()
        .and_then(TwitchOauth::user_id)
        .context("Twitch OAuth could not be found when sending message")?;

    let new_message = NewTwitchMessage::new(channel_id.clone(), user_id.clone(), message);

    let response = send_twitch_message(&twitch_client, new_message).await?;
    if response.is_sent() && !response.dropped() {
        debug!("Sent message, got response: {:?}", response);
    } else {
        error!("Message failed to send: {:?}", response);
    }

    Ok(())
}
