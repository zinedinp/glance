//! The module's hooks into the host: the module itself, the plugin it uses
//! the world through and the look provider.

mod block;
mod convert;
mod entity;
mod look;

use std::cell::OnceCell;

use pumpkin_mod_server::plugin::{
    Context, Plugin, PluginMetadata, Result, Server, register_plugin,
};
use pumpkin_mod_server::{Module, register_look};

thread_local! {
    /// The server, from `on_load`; the look provider finds players through it.
    static SERVER: OnceCell<Server> = const { OnceCell::new() };
}

/// The module, as the host loads it. Its lifecycle has nothing to do: the
/// look provider answers on demand.
#[derive(Default)]
struct Glance;

impl Module for Glance {}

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

pumpkin_mod_server::register_module!(Glance);
register_plugin!(Glance);
register_look!(look::Look);
