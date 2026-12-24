# Merizon porting notes

Merizon targets Horizon's Rust native mod API. Meteor Client is a Java Fabric
mod; Fabric, Yarn, Mixin and the JVM mod runtime are not used here. This project
is therefore a feature-by-feature Rust reimplementation, not a binary-compatible
Fabric replacement.

## Implemented in this build

| Area | Merizon module | Horizon hook(s) | Notes |
| --- | --- | --- | --- |
| Render | Zoom | `zoom` | Hold/toggle zoom, factor, smoothing, turn speed |
| Render | Minimap | `minimap` | Native Horizon minimap settings |
| Render | Clear fog | `render_fog` | Moves fog boundaries past the configured distance |
| Render/Player | Camera distance | `camera_distance` | Optional third-person distance override |
| UI | `/merizon` commands | `register_client_commands`, `command` | Status, toggles, zoom factor |
| Input | Keybinds | `register` key mappings, `client_tick_post` | Zoom and minimap toggles |

## Next porting work

The remaining Meteor modules need separate implementations and, in several
cases, new Horizon host hooks or client services that do not exist today.
Prioritised next work:

1. **Combat/player automation:** reach, auto-tool, auto-eat, auto-respawn,
   rotation and inventory helpers. These require careful hook-by-hook parity and
   server-authoritative behaviour checks.
2. **Render modules:** ESP/tracers/waypoints/chams, nametags, storage ESP,
   block ESP, no-render filters and trajectory previews. Horizon has drawing
   primitives and world hooks, but each feature needs its own data pipeline.
3. **World modules:** timer, no-ghost-blocks, vein miner, auto-smelt and stash
   finder. These interact with movement, packets and chunk state.
4. **HUD and configuration:** Meteor's HUD editor and config system need a
   Horizon-native screen and persistence layer. Merizon currently uses Horizon's
   own Options > Mods settings page and `/merizon` commands.
5. **Fabric migration layer:** not planned as a JVM bridge. A real Fabric
   compatibility layer would need a Java runtime bridge and is outside this
   Rust mod. The Rust-native equivalent is porting behaviour to Horizon hooks.

## Licensing

Meteor Client is GPL-3.0. Merizon is GPL-3.0-or-later, keeps its source public,
and identifies any future adapted code. Features added here are independent
implementations against Horizon's public mod API.
