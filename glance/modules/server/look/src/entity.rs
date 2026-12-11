//! The lines of an entity, from what the host tells about it.

use serde_json::json;

use crate::effects;
use crate::elements::{Element, Line, duration, number, text_line};
use crate::items::Stack;

/// Most effects listed; the rest are left out.
pub const MAX_EFFECTS: usize = 6;

/// Vanilla's armor icon, a full chestplate.
pub const ARMOR_ICON: &str = "minecraft:hud/armor_full";

/// Movement speed attribute to blocks per second, as Jade and the horse
/// community reckon it.
const SPEED_TO_BLOCKS: f64 = 42.16;

/// The entities whose speed, jump and health are worth showing.
const HORSES: [&str; 9] = [
    "minecraft:horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
    "minecraft:llama",
    "minecraft:trader_llama",
    "minecraft:camel",
    "minecraft:camel_husk",
];

/// Whether `id` is a horse-like mount.
#[must_use]
pub fn is_horse(id: &str) -> bool {
    HORSES.contains(&id)
}

/// The exact health of the maximum, which the client may not know
/// (health boost, modified attributes).
#[must_use]
pub fn health(health: f32, max: f32) -> Vec<Line> {
    if max <= 0.0 {
        return Vec::new();
    }
    vec![text_line(
        "look.glance.health",
        vec![
            json!(number(f64::from(health.max(0.0)), 1)),
            json!(number(f64::from(max), 1)),
        ],
    )]
}

/// The armor points, after the armor attribute; none without armor.
#[must_use]
pub fn armor(points: f64) -> Vec<Line> {
    if points.is_nan() || points <= 0.0 {
        return Vec::new();
    }
    vec![vec![
        Element::Icon(ARMOR_ICON.to_owned()),
        Element::Text(json!(number(points, 1))),
    ]]
}

/// An active effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    /// Its id, e.g. `minecraft:speed`.
    pub id: String,
    /// 0 for level I.
    pub amplifier: u32,
    /// Ticks left; 0 for an infinite one.
    pub ticks: u32,
}

/// One line per effect, at most [`MAX_EFFECTS`], in the order given.
#[must_use]
pub fn effects(effects: &[Effect]) -> Vec<Line> {
    effects
        .iter()
        .take(MAX_EFFECTS)
        .map(|effect| {
            vec![Element::Text(effects::with_duration(
                &effect.id,
                effect.amplifier,
                effect.ticks,
            ))]
        })
        .collect()
}

/// The owner of a tamed animal, by name.
#[must_use]
pub fn owner(name: &str) -> Vec<Line> {
    if name.is_empty() {
        return Vec::new();
    }
    vec![text_line("look.glance.owner", vec![json!(name)])]
}

/// Vanilla's `AgeableMob.age`: below 0 the time until a baby grows up,
/// above 0 the time until it can breed again.
#[must_use]
pub fn age(age: i32) -> Vec<Line> {
    let ticks = u64::from(age.unsigned_abs());
    match age {
        ..0 => vec![text_line(
            "look.glance.grows_up",
            vec![json!(duration(ticks))],
        )],
        0 => Vec::new(),
        1.. => vec![text_line(
            "look.glance.breed_cooldown",
            vec![json!(duration(ticks))],
        )],
    }
}

/// A mount's attributes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Horse {
    /// `movement_speed`.
    pub speed: f64,
    /// `jump_strength`.
    pub jump: f64,
    /// `max_health`.
    pub max_health: f64,
}

/// The jump height in blocks from the jump strength, the curve Jade and
/// horse breeders use.
#[must_use]
pub fn jump_height(strength: f64) -> f64 {
    (-0.181_758_495_2 * strength.powi(3)
        + 3.689_713_992 * strength.powi(2)
        + 2.128_599_134 * strength
        - 0.343_930_367)
        .max(0.0)
}

/// Speed in blocks per second, jump height in blocks and the maximum health.
#[must_use]
pub fn horse(stats: Horse) -> Vec<Line> {
    vec![
        text_line(
            "look.glance.horse.speed",
            vec![json!(number(stats.speed * SPEED_TO_BLOCKS, 2))],
        ),
        text_line(
            "look.glance.horse.jump",
            vec![json!(number(jump_height(stats.jump), 2))],
        ),
        text_line(
            "look.glance.horse.health",
            vec![json!(number(stats.max_health, 1))],
        ),
    ]
}

/// What an armor stand holds and wears, as a grid; none when bare.
#[must_use]
pub fn equipment(stacks: Vec<Stack>) -> Vec<Line> {
    if stacks.is_empty() {
        return Vec::new();
    }
    vec![vec![Element::Items(stacks)]]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        ARMOR_ICON, Effect, Horse, MAX_EFFECTS, age, armor, effects, equipment, health, horse,
        is_horse, jump_height, owner,
    };
    use crate::elements::{Element, Line, NO_LINES};
    use crate::items::tests::of;

    fn text(lines: &[Line], line: usize) -> serde_json::Value {
        match lines.get(line).and_then(|line| line.last()) {
            Some(Element::Text(text)) => text.clone(),
            _ => serde_json::Value::Null,
        }
    }

    #[test]
    fn health_as_numbers() {
        assert_eq!(
            text(&health(15.5, 30.0), 0),
            json!({ "translate": "look.glance.health", "with": ["15.5", "30"] })
        );
        assert_eq!(text(&health(-1.0, 20.0), 0)["with"][0], json!("0"));
        assert_eq!(health(5.0, 0.0), NO_LINES);
    }

    #[test]
    fn armor_with_its_icon() {
        assert_eq!(
            armor(12.0),
            vec![vec![
                Element::Icon(ARMOR_ICON.into()),
                Element::Text(json!("12"))
            ]]
        );
        assert_eq!(armor(0.0), NO_LINES);
        assert_eq!(armor(f64::NAN), NO_LINES);
    }

    #[test]
    fn effects_are_listed_and_capped() {
        let speed = Effect {
            id: "minecraft:speed".into(),
            amplifier: 1,
            ticks: 600,
        };
        let lines = effects(std::slice::from_ref(&speed));
        assert_eq!(
            text(&lines, 0),
            json!({
                "translate": "potion.withDuration",
                "with": [
                    {
                        "translate": "potion.withAmplifier",
                        "with": [{ "translate": "effect.minecraft.speed" }, { "translate": "potion.potency.1" }]
                    },
                    "0:30"
                ]
            })
        );
        let many = vec![speed; MAX_EFFECTS + 3];
        assert_eq!(effects(&many).len(), MAX_EFFECTS);
        assert_eq!(effects(&[]), NO_LINES);
    }

    #[test]
    fn owner_by_name() {
        assert_eq!(
            text(&owner("Alex"), 0),
            json!({ "translate": "look.glance.owner", "with": ["Alex"] })
        );
        assert_eq!(owner(""), NO_LINES);
    }

    #[test]
    fn babies_grow_and_adults_cool_down() {
        assert_eq!(
            text(&age(-24000), 0),
            json!({ "translate": "look.glance.grows_up", "with": ["20:00"] })
        );
        assert_eq!(
            text(&age(6000), 0),
            json!({ "translate": "look.glance.breed_cooldown", "with": ["5:00"] })
        );
        assert_eq!(age(0), NO_LINES);
        assert_eq!(text(&age(i32::MIN), 0)["translate"], "look.glance.grows_up");
    }

    #[test]
    fn horse_stats() {
        assert!(is_horse("minecraft:donkey"));
        assert!(!is_horse("minecraft:pig"));
        // Vanilla's best: 0.3375 speed, 1.0 jump strength.
        let lines = horse(Horse {
            speed: 0.3375,
            jump: 1.0,
            max_health: 30.0,
        });
        assert_eq!(lines.len(), 3);
        assert_eq!(text(&lines, 0)["with"][0], json!("14.23"));
        assert_eq!(text(&lines, 1)["with"][0], json!("5.29"));
        assert_eq!(text(&lines, 2)["with"][0], json!("30"));
        assert!(jump_height(0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn armor_stand_items_in_a_grid() {
        let stacks = vec![of("minecraft:iron_helmet", 1), of("minecraft:torch", 3)];
        assert_eq!(
            equipment(stacks.clone()),
            vec![vec![Element::Items(stacks)]]
        );
        assert_eq!(equipment(Vec::new()), NO_LINES);
    }
}
