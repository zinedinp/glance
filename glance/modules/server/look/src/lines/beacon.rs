//! Beacon: its pyramid's levels and the effects it gives.

use serde_json::json;

use crate::effects;
use crate::elements::{Element, Line, text_line, translate_with};
use crate::nbt::{Compound, Tag};

/// The levels, then the primary and secondary effect. The same effect in
/// both slots, on a full pyramid, is the primary at level II.
#[must_use]
pub fn lines(levels: i32, primary: Option<&str>, secondary: Option<&str>) -> Vec<Line> {
    let mut lines = vec![text_line(
        "look.glance.beacon.levels",
        vec![json!(levels.max(0))],
    )];
    if levels <= 0 {
        return lines;
    }
    let doubled = levels >= 4 && primary.is_some() && primary == secondary;
    if let Some(primary) = primary {
        lines.push(vec![Element::Text(translate_with(
            "look.glance.beacon.primary",
            vec![effects::name(primary, u32::from(doubled))],
        ))]);
    }
    if let Some(secondary) = secondary.filter(|_| !doubled) {
        lines.push(vec![Element::Text(translate_with(
            "look.glance.beacon.secondary",
            vec![effects::name(secondary, 0)],
        ))]);
    }
    lines
}

/// The saved `primary_effect` and `secondary_effect` ids. The plugin API
/// gives them only as numbers whose meaning differs inside Pumpkin.
#[must_use]
pub fn effects(nbt: &Compound) -> (Option<&str>, Option<&str>) {
    let effect = |key: &str| match nbt.get(key)? {
        Tag::String(id) if !id.is_empty() => Some(id.as_str()),
        _ => None,
    };
    (effect("primary_effect"), effect("secondary_effect"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{effects, lines};
    use crate::elements::Element;
    use crate::nbt::{Compound, Tag};

    fn text(line: &[Element]) -> serde_json::Value {
        match &line[0] {
            Element::Text(text) => text.clone(),
            _ => serde_json::Value::Null,
        }
    }

    #[test]
    fn levels_and_both_effects() {
        let lines = lines(4, Some("minecraft:speed"), Some("minecraft:regeneration"));
        assert_eq!(lines.len(), 3);
        assert_eq!(
            text(&lines[0]),
            json!({ "translate": "look.glance.beacon.levels", "with": [4] })
        );
        assert_eq!(
            text(&lines[1]),
            json!({ "translate": "look.glance.beacon.primary", "with": [{ "translate": "effect.minecraft.speed" }] })
        );
        assert_eq!(
            text(&lines[2])["with"][0],
            json!({ "translate": "effect.minecraft.regeneration" })
        );
    }

    #[test]
    fn same_effect_twice_is_level_two() {
        let lines = lines(4, Some("minecraft:haste"), Some("minecraft:haste"));
        assert_eq!(lines.len(), 2);
        assert_eq!(
            text(&lines[1])["with"][0]["with"][1],
            json!({ "translate": "potion.potency.1" })
        );
    }

    #[test]
    fn inactive_beacon_shows_its_levels_only() {
        assert_eq!(lines(0, Some("minecraft:speed"), None).len(), 1);
        assert_eq!(lines(2, None, None).len(), 1);
    }

    #[test]
    fn reads_saved_effect_ids() {
        let nbt = Compound(vec![
            (
                "primary_effect".into(),
                Tag::String("minecraft:speed".into()),
            ),
            ("secondary_effect".into(), Tag::Int(3)),
        ]);
        assert_eq!(effects(&nbt), (Some("minecraft:speed"), None));
        assert_eq!(effects(&Compound::default()), (None, None));
    }
}
