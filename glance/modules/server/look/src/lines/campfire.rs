//! Campfire: what cooks on it and how far each item is.

use serde_json::json;

use crate::elements::{Element, Line, duration, progress, translate_with};
use crate::items::stack;
use crate::nbt::{Compound, Tag};

/// One line per cooking item: the item and a bar with the time left, from
/// the saved `Items`, `CookingTimes` and `CookingTotalTimes` (the plugin API
/// has no typed cook times).
#[must_use]
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let times = int_array(nbt, "CookingTimes");
    let totals = int_array(nbt, "CookingTotalTimes");
    let mut slotted: Vec<(usize, Line)> = nbt
        .list("Items")
        .unwrap_or_default()
        .iter()
        .filter_map(|tag| {
            let Tag::Compound(item) = tag else {
                return None;
            };
            let slot = usize::try_from(item.int("Slot").unwrap_or(0)).ok()?;
            let stack = stack(item)?;
            let spent = times.get(slot).copied().unwrap_or(0);
            let total = totals.get(slot).copied().unwrap_or(0);
            let left = u64::try_from(total.saturating_sub(spent)).unwrap_or(0);
            let text = translate_with("look.glance.cooking", vec![json!(duration(left))]);
            Some((
                slot,
                vec![Element::Item(stack), progress(spent, total, text)],
            ))
        })
        .collect();
    slotted.sort_by_key(|(slot, _)| *slot);
    slotted.into_iter().map(|(_, line)| line).collect()
}

fn int_array<'a>(nbt: &'a Compound, key: &str) -> &'a [i32] {
    match nbt.get(key) {
        Some(Tag::IntArray(values)) => values,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::{Element, NO_LINES};
    use crate::items::tests::{item, of};
    use crate::nbt::{Compound, Tag};

    #[test]
    fn each_item_with_its_bar() {
        let nbt = Compound(vec![
            (
                "Items".into(),
                Tag::List(vec![
                    item("minecraft:salmon", 1, 2),
                    item("minecraft:beef", 1, 0),
                ]),
            ),
            ("CookingTimes".into(), Tag::IntArray(vec![150, 0, 300, 0])),
            (
                "CookingTotalTimes".into(),
                Tag::IntArray(vec![600, 0, 600, 0]),
            ),
        ]);
        assert_eq!(
            lines(&nbt),
            vec![
                vec![
                    Element::Item(of("minecraft:beef", 1)),
                    Element::Progress {
                        share: 0.25,
                        text: json!({ "translate": "look.glance.cooking", "with": ["0:22"] })
                    },
                ],
                vec![
                    Element::Item(of("minecraft:salmon", 1)),
                    Element::Progress {
                        share: 0.5,
                        text: json!({ "translate": "look.glance.cooking", "with": ["0:15"] })
                    },
                ],
            ]
        );
    }

    #[test]
    fn empty_campfire_has_no_lines() {
        assert_eq!(lines(&Compound::default()), NO_LINES);
    }
}
