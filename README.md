# Glance

> Under development: early alpha. The mod format and the look panel may change.

A zip mod for Melon that shows what you look at: the block or entity's name, its item and mod, the tool it needs, growth, redstone power, and health. On a server that runs Glance, it also shows what only the server knows: the items in a chest, how far a furnace is, the bees in a hive.

Glance is a clean-room take on the idea of [Jade](https://github.com/Snownee/Jade) and [Jade Addons](https://github.com/Snownee/JadeAddonsFabric). It is not a port: it uses none of their code and is built on Melon's data-driven look panel.

It is also the first public example of a Melon mod that combines data, config and a server WASM module.

## What is in it

```text
glance/
  melon-mod.toml                 id, version, permissions, what the mod provides
  config.toml                    options: the config screen in the launcher and in game
  icon.png
  assets/glance/lang/            English and German texts
  data/glance/look_panel.json    where the panel sits; which options steer it
  data/glance/look/*.json        the lines: header, mod name, harvest, growth, power, health
  wasm/server/look/              server module: look lines for containers, furnaces,
                                 brewing stands, hives, spawners, jukeboxes
```

Everything the client can know is a data rule; nothing on the client runs code. Only server-side facts come from the WASM module: it exports `mod-server:look/provider` (with `pumpkin-mod-server`), and the server asks it while it handles the `melon:look` channel, the handshake and the reach check itself.

## Building

You need Rust with the `wasm32-wasip3` target and the [`pumpkin-mod` tool](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/tool.md):

```sh
rustup target add wasm32-wasip3
cargo install --git https://github.com/zinedinp/pumpkin-mod --no-default-features pumpkin-mod
pumpkin-mod pack
```

This builds the server module and writes `dist/glance.zip`. Drop it into the `mods/` folder of Melon or of a Pumpkin server.

## Options

| Option | Effect |
| --- | --- |
| Panel | Shows the panel. |
| Position, Size | Top left, top or top right; 0.5 to 2. |
| Mod name, Harvest tool, Growth, Redstone power, Health | Each line on or off. |
| Ask the server | Asks servers that run Glance for their lines. |
| Share contents (server) | Lets players see inside blocks they look at, within their reach plus 2 blocks. |

## On vanilla servers

Glance changes nothing a vanilla server sees. Melon asks only servers that registered the `melon:look` channel. Elsewhere, Glance shows only what the client already knows.

## Writing your own lines

Any mod can add lines for its own blocks and entities, or for anyone else's, with a rule file in `data/<ns>/look/`. See [the look panel](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/look-panel.md) and [GUIs](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/gui.md).
