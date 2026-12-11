//! Status effects as vanilla names them: `Speed II (0:30)`.

use serde_json::{Value, json};

use crate::elements::{duration, translate, translate_with};

/// The id `minecraft:mining_fatigue` from a WIT enum's `Debug`
/// (`StatusEffectType::MiningFatigue`); the plugin API names no ids.
#[must_use]
pub fn wit_id(debug: &str) -> String {
    let case = debug.rsplit("::").next().unwrap_or(debug);
    let mut id = String::from("minecraft:");
    for (i, c) in case.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                id.push('_');
            }
            id.push(c.to_ascii_lowercase());
        } else {
            id.push(c);
        }
    }
    id
}

/// An effect's name with its level (`Speed II`); `amplifier` 0 is level I.
#[must_use]
pub fn name(id: &str, amplifier: u32) -> Value {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let effect = translate(&format!("effect.{namespace}.{path}"));
    match amplifier {
        0 => effect,
        // Vanilla's `potion.potency.<n>` goes up to 5 (VI).
        1..=5 => translate_with(
            "potion.withAmplifier",
            vec![effect, translate(&format!("potion.potency.{amplifier}"))],
        ),
        _ => translate_with(
            "potion.withAmplifier",
            vec![effect, json!((u64::from(amplifier) + 1).to_string())],
        ),
    }
}

/// An effect with its time left; 0 ticks is an infinite effect (the plugin
/// API sends vanilla's -1 as 0).
#[must_use]
pub fn with_duration(id: &str, amplifier: u32, ticks: u32) -> Value {
    let time = if ticks == 0 {
        translate("effect.duration.infinite")
    } else {
        json!(duration(u64::from(ticks)))
    };
    translate_with("potion.withDuration", vec![name(id, amplifier), time])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{name, wit_id, with_duration};

    #[test]
    fn ids_from_debug() {
        assert_eq!(
            wit_id("StatusEffectType::MiningFatigue"),
            "minecraft:mining_fatigue"
        );
        assert_eq!(wit_id("Speed"), "minecraft:speed");
        assert_eq!(wit_id("EntityType::ArmorStand"), "minecraft:armor_stand");
    }

    #[test]
    fn names_with_levels() {
        assert_eq!(
            name("minecraft:speed", 0),
            json!({ "translate": "effect.minecraft.speed" })
        );
        assert_eq!(
            name("haste", 1),
            json!({
                "translate": "potion.withAmplifier",
                "with": [{ "translate": "effect.minecraft.haste" }, { "translate": "potion.potency.1" }]
            })
        );
        assert_eq!(name("minecraft:speed", 9)["with"][1], json!("10"));
    }

    #[test]
    fn durations_and_infinite() {
        assert_eq!(
            with_duration("minecraft:poison", 0, 600),
            json!({
                "translate": "potion.withDuration",
                "with": [{ "translate": "effect.minecraft.poison" }, "0:30"]
            })
        );
        assert_eq!(
            with_duration("minecraft:night_vision", 0, 0)["with"][1],
            json!({ "translate": "effect.duration.infinite" })
        );
    }
}
