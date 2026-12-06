//! Registers `melon:look` with each joining player, so Melon starts asking.

use pumpkin_plugin_api_v0_2::{
    Server,
    events::{EventHandler, EventRef, PlayerJoinEvent},
};

use crate::answer::{CHANNEL, REGISTER};

/// Sends `minecraft:register` with `melon:look` on join.
pub struct Register;

impl EventHandler<PlayerJoinEvent> for Register {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else {
            return;
        };
        if let Some(java) = join.player.as_java() {
            java.send_custom_payload(REGISTER.into(), CHANNEL.as_bytes().to_vec())
                .await;
        }
    }
}
