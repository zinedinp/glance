//! Answers `melon:look` block requests with the block entity's lines.

use pumpkin_plugin_api_v0_2::{
    Server,
    common::BlockPos,
    events::{EventHandler, EventRef, PlayerCustomPayloadEvent},
    host::mod_config::{self, Value},
    player::Player,
};

use crate::answer::{self, CHANNEL};
use crate::elements::Line;
use crate::request::{self, Request};
use crate::{lines, nbt};

/// The config option that turns server lines on.
const OPTION: &str = "server_contents";

/// Answers look requests; entities and `{}` get no answer.
pub struct Answer;

impl EventHandler<PlayerCustomPayloadEvent> for Answer {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerCustomPayloadEvent>) {
        let Ok(payload) = event.get() else {
            return;
        };
        if payload.channel != CHANNEL || !enabled() {
            return;
        }
        let Some(Request::Block(pos)) = request::parse(&payload.data) else {
            return;
        };
        let lines = block_lines(&payload.player, pos);
        if let Some(java) = payload.player.as_java() {
            java.send_custom_payload(CHANNEL.into(), answer::block(pos, &lines))
                .await;
        }
    }
}

/// Whether the mod's config has server lines on; off for a plain plugin.
fn enabled() -> bool {
    matches!(mod_config::get(OPTION), Some(Value::Boolean(true)))
}

/// The lines for the block entity at `pos` in the player's world; none out of range.
fn block_lines(player: &Player, pos: [i32; 3]) -> Vec<Line> {
    if !answer::in_range(player.as_entity().get_eye_position(), pos) {
        return Vec::new();
    }
    let [x, y, z] = pos;
    player
        .get_world()
        .get_block_entity_nbt(BlockPos { x, y, z })
        .and_then(|bytes| nbt::read_unnamed(&bytes))
        .map_or_else(Vec::new, |nbt| lines::for_block_entity(&nbt))
}
