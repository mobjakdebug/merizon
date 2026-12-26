# Merizon porting notes

Merizon targets Horizon's Rust native mod API. Meteor Client is a Java Fabric
mod; Fabric, Yarn, Mixin and the JVM mod runtime are not used here. This project
is therefore a feature-by-feature Rust reimplementation, not a binary-compatible
Fabric replacement.

## Implemented in this build

| Area | Merizon module | Horizon hook(s) | Notes |
| --- | --- | --- | --- |
| Render | Zoom | `zoom` | Hold/toggle zoom, factor, smoothing, turn speed |
| Render | Minimap | `minimap` | Native Horizon minimap settings; this is Horizon-native and not one of Meteor's 169 registrations |
| Render | Clear fog | `render_fog` | Moves fog boundaries past the configured distance; Meteor's broader NoRender behavior is still missing |
| Render/Player | Camera distance | `camera_distance` | Optional third-person distance override |
| Player | Rotation | `client_tick_post`, local rotation writes | Simple and smart yaw/pitch locks |
| Movement | AutoJump | `movement_input` | Always, walking, or sprinting conditions; vanilla jump physics |
| Movement | AutoWalk | `movement_input` | Simple directional walking; Smart mode needs Baritone and is unavailable |
| Movement | Parkour | `movement_input`, `ClientHost::block_collision` | Uses the configured inset footprint and a half-block-lowered player box to detect an edge; requests a vanilla jump. The input hook runs before vanilla movement for this tick, while Meteor calls `jumpFromGround` during post-tick. |
| Movement | HighJump | `living_jump_power` | Scales player jump velocity; Horizon requires a finite setting maximum, so the multiplier is capped at 1000 |
| Movement | Spider | `client_tick_post`, local velocity and collision reads | Matches Meteor's horizontal-collision check and 0.2 blocks/tick upward-velocity threshold; the climb-speed setting is capped at 1000 for Horizon's finite range control |
| Movement | Sprint | `movement_input` | Requests sprint through vanilla eligibility; optional stationary request |
| Player | AutoClicker | `client_tick_post`, `client_click_input` | Press/hold input modes and independent delays; screen behavior and module lifecycle are simplified |
| Player | FastUse | `client_click_input`, Horizon config files | All/Some modes, selected item IDs and block items; `/merizon fastuse list|add|remove` manages the sorted `fast_use_items.txt` list |
| Misc | Sound Blocker | `play_sound`, Horizon config files | Blocks selected mixer sources and exact sound IDs; paginated `/merizon sound list [page]` plus `block` and `unblock` manage the sorted `sounds.txt` list, with an IDs-only source option |
| Player | Liquid Interact | `client_tick_pre`, `ClientHost::set_targeting` | Enables the ordinary client pick to include source and flowing fluids. Meteor retries a fluid pick after an ordinary-target miss; Horizon's targeting setting makes fluid-aware picks part of the ordinary target selection. |
| World | Timer | `tick_target_millis` | Client tick speed only; does not change server tick rate |
| Render | TimeChanger | `sky_environment` | Changes client sky time only |
| Render | WeatherChanger | `sky_environment` | Changes client sky rain/thunder only |
| Render | Night vision no flicker | `night_vision_scale` | Removes night vision flicker while that effect is active; this is not fullbright |
| UI | `/merizon` commands | `register_client_commands`, `command` | Status, toggles, zoom factor, module profiles, and paginated FastUse and Sound Blocker ID-list management |
| Input | Keybinds | `register` key mappings, `client_tick_post` | Zoom and minimap toggles plus an unbound, Controls-configurable toggle mapping for each of the 40 catalog modules; modifier choices and bindings persist through Horizon's native keybind storage |

## Core architecture

`mod/src/core.rs` is the canonical catalog for Merizon modules. Each entry has a
stable id, a Meteor-style category, and the Horizon setting that stores its
enabled state. `/merizon modules` lists these entries and `/merizon module
<id> on|off` changes their state. Hook dispatch and settings persistence remain
provided by Horizon; the catalog is the shared foundation for future module
menus and configuration management.

## Remaining coverage

The upstream registry snapshot is in [`METEOR.md`](METEOR.md): 169 registrations
at the recorded Meteor commit. Four complete source-backed implementations in
the current 30-module tranche are HighJump, LiquidInteract, Parkour and Spider;
partial and catalog-only entries do not count toward the tranche, leaving 26.
The table above covers fourteen Meteor modules (AutoJump, AutoWalk, Parkour,
HighJump, Spider, AutoClicker, FastUse, LiquidInteract, Sprint, Rotation, Timer,
TimeChanger, WeatherChanger and Zoom) and several Horizon-native extras; the
other 155 registered Meteor modules are not implemented. AutoJump's LowHop
variant and fullbright are also not implemented.
The registry file includes two optional Baritone integrations; those require a
separate pathing integration and are not present in Horizon's API.

Next work is grouped by shared hooks and host capabilities:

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

### Right Shift menu and Xray

Right Shift opens Merizon's native module grid during play. The buttons show and
change the same enabled values as Horizon settings and `/merizon module`.
Right Shift and Escape close the menu. Category windows, per-module settings
and profile management are still pending.

Xray uses Horizon's block visibility hook and refreshes terrain when toggled.
It keeps Meteor's default 19 vanilla ore blocks and hides other attached block
states entirely. It has no whitelist editor, partial opacity, separate fluid
opacity or exposed-only mode. Gameplay collision and server state are unchanged.
Xray is partial and excluded from the tranche count. In-game behavior remains
unverified.
