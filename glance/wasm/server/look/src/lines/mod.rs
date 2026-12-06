//! The lines a block entity's saved NBT yields, by block entity id.

mod beehive;
mod brewing;
mod container;
mod furnace;
mod jukebox;
mod spawner;

use crate::elements::{Line, items};
use crate::items::Stack;
use crate::nbt::Compound;

/// The lines for a block entity, from its NBT with `id`.
#[must_use]
pub fn for_block_entity(nbt: &Compound) -> Vec<Line> {
    match nbt.string("id").unwrap_or_default() {
        "minecraft:furnace" | "minecraft:blast_furnace" | "minecraft:smoker" => furnace::lines(nbt),
        "minecraft:brewing_stand" => brewing::lines(nbt),
        "minecraft:beehive" | "minecraft:bee_nest" => beehive::lines(nbt),
        "minecraft:mob_spawner" => spawner::lines(nbt),
        "minecraft:jukebox" => jukebox::lines(nbt),
        "minecraft:decorated_pot" => container::pot(nbt),
        _ => container::lines(nbt),
    }
}

/// A grid line of the stacks; none when there are none.
fn grid(stacks: &[Stack]) -> Option<Line> {
    (!stacks.is_empty()).then(|| vec![items(stacks)])
}

#[cfg(test)]
mod tests {
    use super::for_block_entity;
    use crate::elements::Line;
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    #[test]
    fn unknown_block_entities_without_items_have_no_lines() {
        let sign = Compound(vec![("id".into(), Tag::String("minecraft:sign".into()))]);
        assert_eq!(for_block_entity(&sign), NO_LINES);
        assert_eq!(for_block_entity(&Compound::default()), NO_LINES);
    }
}
