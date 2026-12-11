//! Containers, and the single `item` of a decorated pot or a brushable block
//! (suspicious sand and gravel).

use super::grid;
use crate::elements::Line;
use crate::items::{Stack, by_slot, merged, stack};
use crate::nbt::Compound;

/// One grid of the merged stacks; none while empty.
#[must_use]
pub fn lines(stacks: Vec<Stack>) -> Vec<Line> {
    grid(&merged(stacks)).into_iter().collect()
}

/// [`lines`] of a saved `Items` list, for block entities without a typed container.
#[must_use]
pub fn saved(nbt: &Compound) -> Vec<Line> {
    lines(by_slot(nbt.list("Items").unwrap_or_default()))
}

/// The saved `item` of a pot or brushable block, as a grid of one.
#[must_use]
pub fn single(nbt: &Compound) -> Vec<Line> {
    let stacks: Vec<_> = nbt.compound("item").and_then(stack).into_iter().collect();
    grid(&stacks).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::{lines, saved, single};
    use crate::elements::{Element, Line};
    use crate::items::tests::{item, of};
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    #[test]
    fn chest_merges_its_items() {
        let stacks = vec![
            of("minecraft:dirt", 64),
            of("minecraft:wheat_seeds", 12),
            of("minecraft:dirt", 2),
        ];
        assert_eq!(
            lines(stacks),
            vec![vec![Element::Items(vec![
                of("minecraft:dirt", 66),
                of("minecraft:wheat_seeds", 12),
            ])]]
        );
        assert_eq!(lines(Vec::new()), NO_LINES);
    }

    #[test]
    fn saved_items_read_by_slot() {
        let nbt = Compound(vec![(
            "Items".into(),
            Tag::List(vec![
                item("minecraft:stone", 1, 4),
                item("minecraft:dirt", 3, 0),
            ]),
        )]);
        assert_eq!(
            saved(&nbt),
            vec![vec![Element::Items(vec![
                of("minecraft:dirt", 3),
                of("minecraft:stone", 1),
            ])]]
        );
        let loot = Compound(vec![(
            "LootTable".into(),
            Tag::String("minecraft:chests/simple_dungeon".into()),
        )]);
        assert_eq!(saved(&loot), NO_LINES);
    }

    #[test]
    fn single_item_shows() {
        let Tag::Compound(stored) = item("minecraft:emerald", 5, 0) else {
            return;
        };
        let nbt = Compound(vec![("item".into(), Tag::Compound(stored))]);
        assert_eq!(
            single(&nbt),
            vec![vec![Element::Items(vec![of("minecraft:emerald", 5)])]]
        );
        assert_eq!(single(&Compound::default()), NO_LINES);
    }
}
