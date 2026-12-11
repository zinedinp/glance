//! Glance's server module: look panel lines only the server knows about a
//! block or an entity, such as a chest's items, a beacon's effects or a
//! horse's speed. Pumpkin handles the `melon:look` channel and asks the
//! module (`mod-server:look`).
//!
//! The line logic is plain Rust and tests on the host; only `glue` talks to
//! the host, in the WASM build.

pub mod effects;
pub mod elements;
pub mod entity;
pub mod items;
pub mod lines;
pub mod nbt;
pub mod options;

#[cfg(test)]
mod data;
#[cfg(target_family = "wasm")]
mod glue;
