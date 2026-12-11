//! What a block entity holds, through the plugin API's typed block
//! entities; saved NBT where nothing typed exists.

use std::collections::HashMap;

use pumpkin_mod_server::plugin::World;
use pumpkin_mod_server::plugin::block_entity::{BlockEntityType as Kind, ContainerBlockEntity};
use pumpkin_mod_server::plugin::common::BlockPos;
use pumpkin_mod_server::plugin::world::is_block_id_in_tag;

use crate::elements::Line;
use crate::items::Stack;
use crate::lines::furnace::Furnace;
use crate::lines::{
    self, beacon, beehive, brewing, campfire, comparator, container, enchanting, furnace, head,
    jukebox, lectern, name, spawner,
};
use crate::nbt;
use crate::options::Options;

/// The lines for the block entity at `pos`, as far as `options` lets; none
/// without one.
pub async fn lines(world: &World, pos: BlockPos, options: Options) -> Vec<Line> {
    let mut saved = Saved::new(world, pos);
    let mut lines = Vec::new();
    if options.custom_name
        && let Some(nbt) = saved.get()
    {
        lines.extend(name::lines(nbt));
    }
    lines.extend(entity_lines(world, pos, options, &mut saved).await);
    lines
}

/// The lines of the block entity's kind.
async fn entity_lines(
    world: &World,
    pos: BlockPos,
    options: Options,
    saved: &mut Saved<'_>,
) -> Vec<Line> {
    /// A furnace-like block entity's timers and slots.
    macro_rules! furnace {
        ($entity:expr) => {
            if options.contents {
                furnace::lines(&Furnace {
                    cooking_spent: $entity.get_cooking_time_spent(),
                    cooking_total: $entity.get_cooking_total_time(),
                    lit_remaining: $entity.get_lit_time_remaining(),
                    lit_total: $entity.get_lit_total_time(),
                    slots: slots(&$entity.get_container()).await,
                })
            } else {
                Vec::new()
            }
        };
    }

    /// The lines of saved NBT through `$lines`, when `$on`.
    macro_rules! from_saved {
        ($on:expr, $lines:expr) => {
            if $on {
                saved.get().map_or_else(Vec::new, $lines)
            } else {
                Vec::new()
            }
        };
    }

    // Modded block entities have no typed variant.
    let Some(entity) = world.get_block_entity(pos) else {
        return from_saved!(options.contents, lines::saved);
    };
    match entity {
        Kind::FurnaceBlockEntity(entity) => furnace!(entity),
        Kind::BlastingFurnaceBlockEntity(entity) => furnace!(entity),
        Kind::SmokerBlockEntity(entity) => furnace!(entity),
        Kind::BrewingStandBlockEntity(entity) if options.contents => brewing::lines(
            entity.get_brew_time(),
            &slots(&entity.get_container()).await,
        ),
        Kind::BeehiveBlockEntity(entity) if options.contents => {
            beehive::lines(entity.get_bee_count())
        }
        Kind::JukeboxBlockEntity(entity) if options.contents => {
            record(saved, &entity.get_container()).await
        }
        Kind::ComparatorBlockEntity(entity) if options.comparator => {
            comparator::lines(entity.get_output_signal())
        }
        Kind::MobSpawnerBlockEntity(entity) => {
            let mut lines = from_saved!(options.contents, spawner::lines);
            if options.spawner {
                lines.extend(spawner::delay(entity.get_delay()));
            }
            lines
        }
        Kind::LecternBlockEntity(entity) if options.lectern => {
            let book = slots(&entity.get_container()).await.into_iter().next();
            let pages = saved.get().and_then(lectern::pages);
            lectern::lines(book, entity.get_page(), pages)
        }
        Kind::BeaconBlockEntity(entity) if options.beacon => {
            let levels = entity.get_levels();
            match saved.get() {
                Some(nbt) => {
                    let (primary, secondary) = beacon::effects(nbt);
                    beacon::lines(levels, primary, secondary)
                }
                None => beacon::lines(levels, None, None),
            }
        }
        Kind::EnchantingTableBlockEntity(_) if options.enchanting => {
            enchanting::lines(enchanting_power(world, pos))
        }
        Kind::CampfireBlockEntity(_) => from_saved!(options.campfire, campfire::lines),
        Kind::SkullBlockEntity(_) => from_saved!(options.head, head::lines),
        Kind::BrushableBlockBlockEntity(_) => from_saved!(options.brushable, container::single),
        Kind::DecoratedPotBlockEntity(_) => from_saved!(options.contents, container::single),
        other if options.contents => match items_of(other) {
            Some(items) => container::lines(slots(&items).await),
            None => from_saved!(true, lines::saved),
        },
        _ => Vec::new(),
    }
}

/// The block entity's saved NBT, read once and only when asked for.
struct Saved<'a> {
    world: &'a World,
    pos: BlockPos,
    nbt: Read,
}

/// Whether the NBT was read, and what it held.
enum Read {
    NotYet,
    Done(Option<nbt::Compound>),
}

impl<'a> Saved<'a> {
    const fn new(world: &'a World, pos: BlockPos) -> Self {
        Self {
            world,
            pos,
            nbt: Read::NotYet,
        }
    }

    fn get(&mut self) -> Option<&nbt::Compound> {
        if matches!(self.nbt, Read::NotYet) {
            let bytes = self.world.get_block_entity_nbt(self.pos);
            self.nbt = Read::Done(bytes.and_then(|bytes| nbt::read_unnamed(&bytes)));
        }
        match &self.nbt {
            Read::Done(nbt) => nbt.as_ref(),
            Read::NotYet => None,
        }
    }
}

/// The container of a block entity that keeps `Items`, as vanilla saves
/// them.
fn items_of(entity: Kind) -> Option<ContainerBlockEntity> {
    Some(match entity {
        Kind::ChestBlockEntity(entity) => entity.get_container(),
        Kind::TrappedChestBlockEntity(entity) => entity.get_container(),
        Kind::BarrelBlockEntity(entity) => entity.get_container(),
        Kind::ShulkerBoxBlockEntity(entity) => entity.get_container(),
        Kind::HopperBlockEntity(entity) => entity.get_container(),
        Kind::DispenserBlockEntity(entity) => entity.get_container(),
        Kind::DropperBlockEntity(entity) => entity.get_container(),
        Kind::CrafterBlockEntity(entity) => entity.get_container(),
        Kind::ChiseledBookshelfBlockEntity(entity) => entity.get_container(),
        Kind::ShelfBlockEntity(entity) => entity.get_container(),
        _ => return None,
    })
}

/// The container's stacks, by slot.
async fn slots(container: &ContainerBlockEntity) -> Vec<Stack> {
    let mut stacks = Vec::new();
    for slot in 0..container.get_size() {
        let Some(stack) = container.get_stack(slot) else {
            continue;
        };
        let id = stack.get_registry_key().await;
        if let Some(stack) = Stack::new(&id, u32::from(stack.get_count().await)) {
            stacks.push(stack);
        }
    }
    stacks
}

/// The jukebox's record; the song of a non-vanilla disc from the saved NBT.
async fn record(saved: &mut Saved<'_>, container: &ContainerBlockEntity) -> Vec<Line> {
    let Some(disc) = slots(container).await.into_iter().next() else {
        return Vec::new();
    };
    let song = if jukebox::vanilla_song(&disc.id).is_some() {
        None
    } else {
        saved.get().and_then(jukebox::saved_song)
    };
    jukebox::lines(&disc, song.as_deref())
}

/// The enchanting table's power from the blocks around it, each block's
/// tags asked once.
fn enchanting_power(world: &World, table: BlockPos) -> u32 {
    let mut tagged: HashMap<(u16, &str), bool> = HashMap::new();
    let mut is = |(x, y, z): (i32, i32, i32), tag: &'static str| {
        let block = world.get_block_id(BlockPos {
            x: table.x + x,
            y: table.y + y,
            z: table.z + z,
        });
        *tagged
            .entry((block, tag))
            .or_insert_with(|| is_block_id_in_tag(block, tag))
    };
    let mut seen = Vec::new();
    let providers: Vec<_> = enchanting::offsets()
        .filter(|offset| is(*offset, "minecraft:enchantment_power_provider"))
        .collect();
    enchanting::power(
        |offset| providers.contains(&offset),
        |between| {
            if let Some((_, open)) = seen.iter().find(|(at, _)| *at == between) {
                return *open;
            }
            let open = is(between, "minecraft:enchantment_power_transmitter");
            seen.push((between, open));
            open
        },
    )
}
