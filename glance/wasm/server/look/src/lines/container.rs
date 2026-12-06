//! Containers with an `Items` list, and the decorated pot's single `item`.

use super::grid;
use crate::elements::Line;
use crate::items::{by_slot, merged, stack};
use crate::nbt::Compound;

/// One grid of the merged `Items`; none while empty or still holding a loot table.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let stacks = merged(by_slot(nbt.list("Items").unwrap_or_default()));
    grid(&stacks).into_iter().collect()
}

/// The pot's `item`, as a grid of one.
pub fn pot(nbt: &Compound) -> Vec<Line> {
    let stacks: Vec<_> = nbt.compound("item").and_then(stack).into_iter().collect();
    grid(&stacks).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{lines, pot};
    use crate::elements::Line;
    use crate::items::tests::item;
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    #[test]
    fn chest_merges_its_items() {
        let nbt = Compound(vec![
            ("id".into(), Tag::String("minecraft:chest".into())),
            (
                "Items".into(),
                Tag::List(vec![
                    item("minecraft:dirt", 64, 0),
                    item("minecraft:wheat_seeds", 12, 4),
                    item("minecraft:dirt", 2, 9),
                ]),
            ),
        ]);
        let expected = json!([[{
            "items": [
                { "item": "minecraft:dirt", "count": 66 },
                { "item": "minecraft:wheat_seeds", "count": 12 }
            ],
            "columns": 9
        }]]);
        assert_eq!(json!(lines(&nbt)), expected);
    }

    #[test]
    fn empty_or_unlooted_chest_has_no_lines() {
        let empty = Compound(vec![("Items".into(), Tag::List(Vec::new()))]);
        assert_eq!(lines(&empty), NO_LINES);
        let loot = Compound(vec![(
            "LootTable".into(),
            Tag::String("minecraft:chests/simple_dungeon".into()),
        )]);
        assert_eq!(lines(&loot), NO_LINES);
    }

    #[test]
    fn pot_shows_its_item() {
        let Tag::Compound(stored) = item("minecraft:emerald", 5, 0) else {
            return;
        };
        let nbt = Compound(vec![("item".into(), Tag::Compound(stored))]);
        assert_eq!(
            json!(pot(&nbt)),
            json!([[{ "items": [{ "item": "minecraft:emerald", "count": 5 }], "columns": 9 }]])
        );
        assert_eq!(pot(&Compound::default()), NO_LINES);
    }
}
