//! The module's hooks into the host: the plugin it loads as and the look provider.

mod block;
mod convert;
mod look;

use std::cell::OnceCell;

use pumpkin_mod_server::{Context, Plugin, PluginMetadata, Result, Server, register_plugin};

thread_local! {
    /// The server, from `on_load`; the look provider finds players through it.
    static SERVER: OnceCell<Server> = const { OnceCell::new() };
}

/// The module, as the host loads it.
struct Glance;

impl Plugin for Glance {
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
        SERVER.with(|server| {
            server.get_or_init(|| context.get_server());
        });
        std::future::ready(Ok(()))
    }
}

register_plugin!(Glance);
pumpkin_mod_server::register_look!(look::Look);
