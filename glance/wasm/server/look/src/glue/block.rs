//! What a block entity holds, through the plugin API's typed block
//! entities; saved NBT only where nothing typed exists.

use pumpkin_mod_server::World;
use pumpkin_mod_server::block_entity::{BlockEntityType as Kind, ContainerBlockEntity};
use pumpkin_mod_server::common::BlockPos;

use crate::elements::Line;
use crate::items::Stack;
use crate::lines::furnace::Furnace;
use crate::lines::{self, beehive, brewing, container, furnace, jukebox};
use crate::nbt;

/// The lines for the block entity at `pos`; none without one.
pub async fn lines(world: &World, pos: BlockPos) -> Vec<Line> {
    /// A furnace-like block entity's timers and slots.
    macro_rules! furnace {
        ($entity:expr) => {
            furnace::lines(&Furnace {
                cooking_spent: $entity.get_cooking_time_spent(),
                cooking_total: $entity.get_cooking_total_time(),
                lit_remaining: $entity.get_lit_time_remaining(),
                lit_total: $entity.get_lit_total_time(),
                slots: slots(&$entity.get_container()).await,
            })
        };
    }

    // Modded block entities have no typed variant.
    let Some(entity) = world.get_block_entity(pos) else {
        return saved(world, pos);
    };
    match entity {
        Kind::FurnaceBlockEntity(entity) => furnace!(entity),
        Kind::BlastingFurnaceBlockEntity(entity) => furnace!(entity),
        Kind::SmokerBlockEntity(entity) => furnace!(entity),
        Kind::BrewingStandBlockEntity(entity) => brewing::lines(
            entity.get_brew_time(),
            &slots(&entity.get_container()).await,
        ),
        Kind::BeehiveBlockEntity(entity) => beehive::lines(entity.get_bee_count()),
        Kind::JukeboxBlockEntity(entity) => record(world, pos, &entity.get_container()).await,
        other => match items_of(other) {
            Some(items) => container::lines(slots(&items).await),
            None => saved(world, pos),
        },
    }
}

/// The container of a block entity that keeps `Items`, as vanilla saves
/// them. Campfires keep theirs too, but have no typed container in Pumpkin.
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
async fn record(world: &World, pos: BlockPos, container: &ContainerBlockEntity) -> Vec<Line> {
    let Some(disc) = slots(container).await.into_iter().next() else {
        return Vec::new();
    };
    let song = if jukebox::vanilla_song(&disc.id).is_some() {
        None
    } else {
        saved_nbt(world, pos).and_then(|nbt| jukebox::saved_song(&nbt))
    };
    jukebox::lines(&disc, song.as_deref())
}

fn saved(world: &World, pos: BlockPos) -> Vec<Line> {
    saved_nbt(world, pos).map_or_else(Vec::new, |nbt| lines::saved(&nbt))
}

fn saved_nbt(world: &World, pos: BlockPos) -> Option<nbt::Compound> {
    nbt::read_unnamed(&world.get_block_entity_nbt(pos)?)
}
