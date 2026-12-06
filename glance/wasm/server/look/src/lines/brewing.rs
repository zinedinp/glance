//! Brewing stand: the brew bar and its slots.

use super::grid;
use crate::elements::{Line, progress, translate};
use crate::items::by_slot;
use crate::nbt::Compound;

/// Vanilla's brew time, for NBT without `total_brew_time`.
const DEFAULT_BREW_TIME: i32 = 400;

/// The brew bar, then the potion, ingredient and fuel slots.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    // `BrewTime` counts down to 0; 0 means not brewing.
    let left = nbt.int("BrewTime").unwrap_or(0);
    let total = nbt
        .int("total_brew_time")
        .filter(|total| *total > 0)
        .unwrap_or(DEFAULT_BREW_TIME);
    let done = if left > 0 { total - left } else { 0 };
    let mut lines = vec![vec![progress(
        done,
        total,
        translate("look.glance.brewing"),
    )]];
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
    fn brew_bar_counts_up() {
        let nbt = Compound(vec![
            ("BrewTime".into(), Tag::Int(100)),
            ("total_brew_time".into(), Tag::Int(400)),
            (
                "Items".into(),
                Tag::List(vec![
                    item("minecraft:nether_wart", 1, 3),
                    item("minecraft:potion", 1, 0),
                ]),
            ),
        ]);
        let lines = lines(&nbt);
        assert_eq!(
            json!(lines[0]),
            json!([{ "progress": 0.75, "text": { "translate": "look.glance.brewing" } }])
        );
        assert_eq!(
            lines[1][0]["items"],
            json!([
                { "item": "minecraft:potion", "count": 1 },
                { "item": "minecraft:nether_wart", "count": 1 }
            ])
        );
    }

    #[test]
    fn idle_stand_is_empty() {
        let lines = lines(&Compound(vec![("BrewTime".into(), Tag::Int(0))]));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0][0]["progress"], json!(0.0));
    }
}
