//! The lines of each kind of block entity, from what the host tells about it.

pub mod beacon;
pub mod beehive;
pub mod brewing;
pub mod campfire;
pub mod comparator;
pub mod container;
pub mod enchanting;
pub mod furnace;
pub mod head;
pub mod jukebox;
pub mod lectern;
pub mod name;
pub mod spawner;

use crate::elements::{Element, Line};
use crate::items::Stack;

/// Where the lines sort among the panel's lines.
pub const ORDER: i32 = 500;

/// Most lines the host takes from one source.
pub const MAX_LINES: usize = 16;

/// `lines`, cut to [`MAX_LINES`].
#[must_use]
pub fn capped(mut lines: Vec<Line>) -> Vec<Line> {
    lines.truncate(MAX_LINES);
    lines
}

/// A grid line of the stacks; none when there are none.
fn grid(stacks: &[Stack]) -> Option<Line> {
    (!stacks.is_empty()).then(|| vec![Element::Items(stacks.to_vec())])
}

/// The lines of a block entity without typed access, from its saved NBT with `id`.
#[must_use]
pub fn saved(nbt: &crate::nbt::Compound) -> Vec<Line> {
    match nbt.string("id").unwrap_or_default() {
        "minecraft:mob_spawner" => spawner::lines(nbt),
        "minecraft:decorated_pot" => container::single(nbt),
        _ => container::saved(nbt),
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_LINES, capped, saved};
    use crate::elements::Line;
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    #[test]
    fn unknown_block_entities_without_items_have_no_lines() {
        let sign = Compound(vec![("id".into(), Tag::String("minecraft:sign".into()))]);
        assert_eq!(saved(&sign), NO_LINES);
        assert_eq!(saved(&Compound::default()), NO_LINES);
    }

    #[test]
    fn caps_the_lines() {
        let lines: Vec<Line> = (0..20).map(|_| Vec::new()).collect();
        assert_eq!(capped(lines).len(), MAX_LINES);
    }
}
