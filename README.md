# Glance

> Under development: early alpha. The mod format and the look panel may change.

A zip mod for Melon that shows what you look at: the block, fluid or entity's name, its item and mod, the tool it needs, growth, redstone parts, doors, honey and health. On a server that runs Glance, it also shows what only the server knows: the items in a chest, how far a furnace is, a beacon's effects, a horse's speed.

Glance is a clean-room take on the idea of [Jade](https://github.com/Snownee/Jade) and [Jade Addons](https://github.com/Snownee/JadeAddonsFabric). It is not a port: it uses none of their code and is built on Melon's data-driven look panel.

It is also the first public example of a Melon mod that combines data, config and a server module.

## What is in it

```text
glance/
  melon-mod.toml                 id, version, permissions, what the mod provides
  config.toml                    options: the config screen in the launcher and in game
  icon.png
  assets/glance/lang/            English and German texts
  data/glance/look_panel.json    where the panel sits; which options steer it
  data/glance/look/*.json        the lines: header, mod name, harvest, growth, power,
                                 redstone, note blocks, doors, honey, fluids, health, details
  modules/server/look/           server module: lines only the server knows
```

Everything the client can know is a data rule; nothing on the client runs code. Only server-side facts come from the server module: it exports `mod-server:look/provider` (`pumpkin-mod-server` with the features `look` and `plugin`), and the server asks it while it handles the `melon:look` channel, the handshake and the reach check itself.

Glance is a `both` mod with `client = "optional"`: players without it can join a server that runs it, and a version mismatch is only a warning in chat.

## Building

You need Rust with the `wasm32-wasip3` target and the [`pumpkin-mod` tool](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/tool.md):

```sh
rustup target add wasm32-wasip3
cargo install --git https://github.com/zinedinp/pumpkin-mod --no-default-features pumpkin-mod
pumpkin-mod pack
```

This builds the server module and writes `dist/glance.zip`. Drop it into the `mods/` folder of Melon or of a Pumpkin server.

The module's line logic and the data files are tested on the host:

```sh
cd glance/modules/server/look
cargo test
```

## Options

| Option | Effect |
| --- | --- |
| Panel | Shows the panel. |
| Position, Offset across, Offset down | One of nine anchors (corners, edges, centre), then up to 1000 GUI pixels from it. |
| Size, Background opacity | 0.5 to 2; 0 (see-through) to 255. |
| Details while sneaking | Sneaking counts as holding the details key (controls: *Look panel details*). |
| Mod name, Harvest tool, Growth, Redstone power, Redstone parts, Note blocks, Doors and gates, Honey level, Health, Owner, Details | Each line on or off. |
| Fluids | Shows water and lava with their level; off by default, so the panel looks through them. |
| Ask the server | Asks servers that run Glance for their lines. |
| Server: Blocks | Each on its own: share contents, comparator output, spawner delay, lectern book and page, beacon levels and effects, enchanting power, campfire cooking, player head owner, custom names, suspicious sand and gravel. |
| Server: Entities | Each on its own: exact health, armor, effects, owner, growing up and breeding, horse stats, armor stand items. |

Server options are read by the server, so its admin decides what players may see. Everything is shown only within the player's reach plus 2 blocks.

## What the lines show

On the client, from data rules:

- The name and item of a block, fluid or entity, and the mod that adds it.
- The tool kind a block needs, with a check or a cross for the item in hand; *Unbreakable* for bedrock. With details: the tool kind as text.
- Growth of crops, cocoa, nether wart and sweet berry bushes; *Mature* when fully grown.
- Redstone power; levers and buttons on or off; a repeater's delay and lock; a comparator's mode.
- A note block's note and instrument; whether a door, trapdoor or fence gate is open; a hive's honey level.
- Fluids: source, falling or level.
- Health as hearts, not for armor stands.
- The owner of a tamed wolf, cat, parrot or nautilus, while that player is in the player list.
- With details: the id, the block state, a tamed animal, a primed fuse.

From the server module:

- Blocks: container contents, furnace and brewing bars, bees in a hive, a jukebox's record, a spawner's mob and next spawn, a decorated pot's item, a comparator's output, a lectern's book and page, a beacon's levels and effects, an enchanting table's power, campfire cook times, a player head's owner, a container's custom name, the item in suspicious sand or gravel.
- Entities: health and maximum as numbers, armor, active effects with their time, the owner of a tamed wolf or cat when the client cannot name it (the same line shows once), the time until a baby grows up or an animal can breed again, a horse's speed, jump height and maximum health, an armor stand's items.

### Open

The plugin API (`pumpkin:plugin@0.2.0`) does not tell these yet, so Glance leaves them out:

- Owners of horses, llamas and other mounts, and owners who are offline: a mount's owner is not in its synced data, the plugin API has typed owners only for wolves and cats, and neither the client's player list nor the API knows the names of offline players.
- Chicken and turtle egg timers, zombie villager and other conversion timers.
- A mount's own data beyond its attributes (taming temper, variants).
- Note block instruments as translated names: the look panel has no way to build a text key from a value.
- Beacon effects come from the saved NBT, as the API's effect numbers mean different things inside Pumpkin.

## On vanilla servers

Glance changes nothing a vanilla server sees. Melon asks only servers that registered the `melon:look` channel. Elsewhere, Glance shows only what the client already knows.

## Writing your own lines

Any mod can add lines for its own blocks, fluids and entities, or for anyone else's, with a rule file in `data/<ns>/look/`. See [the look panel](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/look-panel.md) and [GUIs](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/gui.md).
