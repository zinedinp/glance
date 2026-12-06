//! Glance's server module: answers Melon's `melon:look` requests with what only the
//! server knows about a block, such as a chest's items or a furnace's progress.

pub mod answer;
pub mod elements;
pub mod items;
pub mod lines;
pub mod nbt;
pub mod request;

#[cfg(target_family = "wasm")]
mod glue;
