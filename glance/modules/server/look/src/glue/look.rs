//! The look provider: lines for the block or entity a player looks at. The
//! host has checked the reach already.

use pumpkin_mod_server::config::{self, Value};
use pumpkin_mod_server::look::{Answer, Provider, Request, Target};
use pumpkin_mod_server::plugin::common::BlockPos;
use pumpkin_mod_server::plugin::host::uuid;
use pumpkin_mod_server::plugin::{Player, World};

use super::{SERVER, block, convert, entity};
use crate::lines::{ORDER, capped};
use crate::options::Options;

/// Answers look requests for blocks and entities.
pub struct Look;

impl Provider for Look {
    async fn gather(request: Request) -> Option<Answer> {
        let options = Options::read(|id| match config::get(id)? {
            Value::Boolean(on) => Some(on),
            _ => None,
        });
        let lines = match request.target {
            Target::Block((x, y, z)) if options.any_block() => {
                let world = player(&request.player)?.get_world();
                block::lines(&world, BlockPos { x, y, z }, options).await
            }
            Target::Entity(id) if options.any_entity() => {
                let world: World = player(&request.player)?.get_world();
                let target = world.get_entity_by_id(id)?;
                entity::lines(&target, options).await
            }
            _ => return None,
        };
        (!lines.is_empty()).then(|| Answer {
            order: ORDER,
            lines: capped(lines).into_iter().map(convert::line).collect(),
        })
    }
}

/// The online player with this UUID.
fn player(id: &str) -> Option<Player> {
    let id = uuid::parse(id)?;
    SERVER.with(|server| server.get()?.get_player_by_uuid(id))
}

/// The name of the online player with this UUID.
pub fn player_name(id: uuid::Uuid) -> Option<String> {
    SERVER.with(|server| Some(server.get()?.get_player_by_uuid(id)?.get_name()))
}
