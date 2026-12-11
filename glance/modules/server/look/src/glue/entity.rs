//! What the server knows about an entity: live health, armor, effects,
//! owner, age, a mount's stats and an armor stand's items.

use pumpkin_mod_server::plugin::Attribute;
use pumpkin_mod_server::plugin::world::{Entity, EquipmentSlot, LivingEntity, MobData};

use super::look::player_name;
use crate::effects::wit_id;
use crate::elements::Line;
use crate::entity::{self, Effect, Horse};
use crate::items::Stack;
use crate::options::Options;

/// An armor stand's slots, in the order the grid shows them.
const STAND_SLOTS: [EquipmentSlot; 6] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
    EquipmentSlot::MainHand,
    EquipmentSlot::OffHand,
];

/// The lines for `target`, as far as `options` lets; none for an entity
/// that is not alive (items, boats, paintings).
pub async fn lines(target: &Entity, options: Options) -> Vec<Line> {
    let Some(living) = target.as_living() else {
        return Vec::new();
    };
    let kind = wit_id(&format!("{:?}", target.get_type()));
    let stand = kind == "minecraft:armor_stand";
    let mut lines = Vec::new();
    if options.health && !stand {
        lines.extend(entity::health(living.get_health(), living.get_max_health()));
    }
    if options.armor && !stand {
        lines.extend(entity::armor(living.get_attribute_value(Attribute::Armor)));
    }
    if options.horse && entity::is_horse(&kind) {
        lines.extend(entity::horse(Horse {
            speed: living.get_attribute_value(Attribute::MovementSpeed),
            jump: living.get_attribute_value(Attribute::JumpStrength),
            max_health: f64::from(living.get_max_health()),
        }));
    }
    if options.owner
        && let Some(name) = owner(target)
    {
        lines.extend(entity::owner(&name));
    }
    if options.age && !stand {
        lines.extend(entity::age(living.get_age()));
    }
    if options.effects {
        lines.extend(entity::effects(&effects(&living)));
    }
    if options.armor_stand && stand {
        lines.extend(entity::equipment(equipment(&living).await));
    }
    lines
}

/// The name of a tamed wolf's or cat's owner, while the owner is online;
/// the plugin API tells no other owners and keeps no name cache.
fn owner(target: &Entity) -> Option<String> {
    let id = match target.as_mob()?.get_mob_data() {
        MobData::Wolf(wolf) if wolf.is_tamed => wolf.owner?,
        MobData::Cat(cat) if cat.is_tamed => cat.owner?,
        _ => return None,
    };
    player_name(id)
}

/// The active effects, with their ids.
fn effects(living: &LivingEntity) -> Vec<Effect> {
    living
        .get_active_effects()
        .into_iter()
        .map(|effect| Effect {
            id: wit_id(&format!("{:?}", effect.effect_type)),
            amplifier: u32::from(effect.amplifier),
            ticks: effect.duration,
        })
        .collect()
}

/// What the entity wears and holds.
async fn equipment(living: &LivingEntity) -> Vec<Stack> {
    let mut stacks = Vec::new();
    for slot in STAND_SLOTS {
        let Some(stack) = living.get_equipment(slot) else {
            continue;
        };
        let id = stack.get_registry_key().await;
        if let Some(stack) = Stack::new(&id, u32::from(stack.get_count().await)) {
            stacks.push(stack);
        }
    }
    stacks
}
