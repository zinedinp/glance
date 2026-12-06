//! The plugin's hooks into the host: registration on join and answers to look requests.

mod join;
mod look;

use pumpkin_plugin_api_v0_2::{
    Context, EventPriority, Plugin, PluginMetadata, Result,
    events::{PlayerCustomPayloadEvent, PlayerJoinEvent},
    register_plugin,
};

/// The module, as the host loads it.
struct Look;

impl Plugin for Look {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "glance-look".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Zinedin Polic".into()],
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    fn on_load(&self, context: Context) -> impl Future<Output = Result<()>> {
        // Neither handler edits its event, so both register as notifications.
        context.register_event_handler::<PlayerJoinEvent, _>(
            join::Register,
            EventPriority::Normal,
            false,
        );
        context.register_event_handler::<PlayerCustomPayloadEvent, _>(
            look::Answer,
            EventPriority::Normal,
            false,
        );
        std::future::ready(Ok(()))
    }
}

register_plugin!(Look);
