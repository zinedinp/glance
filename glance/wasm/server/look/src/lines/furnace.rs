//! Furnace, blast furnace and smoker: smelting and fuel bars, then their slots.

use super::grid;
use crate::elements::{Line, progress, translate};
use crate::items::by_slot;
use crate::nbt::Compound;

/// The smelting bar, the fuel bar and the input, fuel and output slots.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let value = |key| nbt.int(key).unwrap_or(0);
    let mut lines = vec![
        vec![progress(
            value("cooking_time_spent"),
            value("cooking_total_time"),
            translate("look.glance.smelting"),
        )],
        vec![progress(
            value("lit_time_remaining"),
            value("lit_total_time"),
            translate("look.glance.fuel"),
        )],
    ];
    lines.extend(grid(&by_slot(nbt.list("Items").unwrap_or_default())));
    lines
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::items::tests::item;
    use crate::nbt::{Compound, Tag};

    #[test]
    fn shows_bars_and_slots_in_order() {
        let nbt = Compound(vec![
            ("id".into(), Tag::String("minecraft:smoker".into())),
            ("cooking_total_time".into(), Tag::Short(200)),
            ("cooking_time_spent".into(), Tag::Short(50)),
            ("lit_total_time".into(), Tag::Short(1600)),
            ("lit_time_remaining".into(), Tag::Short(400)),
            (
                "Items".into(),
                Tag::List(vec![
                    item("minecraft:cooked_beef", 3, 2),
                    item("minecraft:beef", 5, 0),
                    item("minecraft:coal", 7, 1),
                ]),
            ),
        ]);
        let expected = json!([
            [{ "progress": 0.25, "text": { "translate": "look.glance.smelting" } }],
            [{ "progress": 0.25, "text": { "translate": "look.glance.fuel" } }],
            [{
                "items": [
                    { "item": "minecraft:beef", "count": 5 },
                    { "item": "minecraft:coal", "count": 7 },
                    { "item": "minecraft:cooked_beef", "count": 3 }
                ],
                "columns": 9
            }]
        ]);
        assert_eq!(json!(lines(&nbt)), expected);
    }

    #[test]
    fn idle_furnace_shows_empty_bars_only() {
        let lines = lines(&Compound::default());
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0][0]["progress"], json!(0.0));
        assert_eq!(lines[1][0]["progress"], json!(0.0));
    }
}
