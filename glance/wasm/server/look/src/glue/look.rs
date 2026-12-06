//! The look provider: lines for the block a player looks at. The host has
//! checked the reach already.

use pumpkin_mod_server::World;
use pumpkin_mod_server::common::BlockPos;
use pumpkin_mod_server::config::{self, Value};
use pumpkin_mod_server::host::uuid;
use pumpkin_mod_server::look::{Answer, Provider, Request, Target};

use super::{SERVER, block, convert};
use crate::lines::ORDER;

/// The config option that turns server lines on.
const OPTION: &str = "server_contents";

/// Answers look requests for blocks; entities get none.
pub struct Look;

impl Provider for Look {
    async fn gather(request: Request) -> Option<Answer> {
        if !matches!(config::get(OPTION), Some(Value::Boolean(true))) {
            return None;
        }
        let Target::Block((x, y, z)) = request.target else {
            return None;
        };
        let world = player_world(&request.player)?;
        let lines = block::lines(&world, BlockPos { x, y, z }).await;
        (!lines.is_empty()).then(|| Answer {
            order: ORDER,
            lines: lines.into_iter().map(convert::line).collect(),
        })
    }
}

/// The world of the online player with this UUID.
fn player_world(player: &str) -> Option<World> {
    let id = uuid::parse(player)?;
    SERVER.with(|server| Some(server.get()?.get_player_by_uuid(id)?.get_world()))
}
