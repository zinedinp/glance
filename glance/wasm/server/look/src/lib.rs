//! Glance's server module: look panel lines only the server knows about a
//! block, such as a chest's items or a furnace's progress. Pumpkin handles
//! the `melon:look` channel and asks the module (`mod-server:look`).

pub mod elements;
pub mod items;
pub mod lines;
pub mod nbt;

#[cfg(target_family = "wasm")]
mod glue;
