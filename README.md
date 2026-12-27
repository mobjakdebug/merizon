# Merizon

Merizon is a Rust client mod for [Horizon](https://github.com/horizon-rust/horizon),
built against Horizon's native mod API. It is an independent implementation of
utility modules for Horizon and does not contain Meteor or Fabric source code.

## Status

This repository is an early, working Rust port of utility concepts from
[Meteor Client](https://github.com/MeteorDevelopment/meteor-client). It is **not**
Fabric compatibility and does not yet implement Meteor's full feature set.
Horizon has its own Rust mod API; Fabric/Java mods are not loaded by this mod.
See [PORTING.md](PORTING.md) for the current scope and the next porting work.

## Install on 26.4.1

Download **one** `.hmod` from [Releases](https://github.com/mobjakdebug/merizon/releases).
Leave the `.hmod` intact. Close the game and choose **Open folder** on the instance you play.
Move previous copies of Merizon out of both mod folders, including any unpacked Merizon directory.

### Native (recommended)

Put `merizon.hmod` in `horizon-native-mods/`, enable it and rebuild the instance.
The package targets game `26.4.1` and Horizon Nightly `0342a42`. On other Nightlies the
launcher can compare `uses.json` inside the package with the selected build's API.
If the log says **merizon was left out**, the build completed without Merizon. Check the
active instance, update the launcher and selected game to a matching Nightly, and rebuild.
Confirm the loaded version in-game with `/merizon status`.

### WebAssembly fallback (including Windows PE 0x014c)

1. Use a Horizon build with WebAssembly mod support. Other enabled native mods can still trigger a native build.
2. Put `merizon-wasm.hmod` in `horizon-mods/`. In `horizon-mods.txt` beside `options.txt`,
   add or update the single line `mod.merizon:true`. Keep your other settings.
3. Start the instance with **Play**. Check **Options → Mods → Merizon** and `/merizon status`.

Horizon checks `versions/<base>/horizon-client.exe` in the launcher data folder before compiling native mods.
The x86 code `0x014c` fails this check before the compiler is queried. A normal rebuild can use a previous
native build as its base; Update can use a newer installed release. To target a known working installed
version explicitly, run `horizon-launcher native-build --version <tag>` with the native package installed
and that instance selected. This changes the instance to the resulting build on success.

## Features

- **Zoom** — hold-to-zoom or toggle-to-zoom with configurable factor, smoothing,
  and mouse turn speed.
- **Minimap** — Horizon's native minimap with configurable corner, size, scale,
  rotation, and shape.
- **Clear fog** — pushes client-side fog starts and ends beyond a configurable
  distance.
- **Camera distance** — optional third-person camera distance override.
- **Movement and player input** — simple AutoWalk, conditional AutoJump, Sprint,
  HighJump, Parkour, Spider, LiquidInteract, Rotation lock, AutoClicker, and FastUse.
- **Combat** — Aim Assist smoothly tracks nearby living entities inside configured
  range/FOV, and Trigger Bot queues regular attacks when a target is under the
  crosshair and the attack cooldown is ready.
- **Freecam** — move and look around with the camera while local player movement
  and mouse turns are suppressed.
- **World/render controls** — client tick timer, client sky time and weather,
  and an option to remove night-vision flicker while the effect is active.
- **Keybinds** — `C` zooms, `M` toggles the minimap, and every module has an
  unbound toggle mapping. Rebind in Options > Controls under Merizon or open a
  module's detail panel and click its keybind row.
- **Module settings** — right-click any module in the GUI to open its settings.
  Toggle settings switch on click, choice settings cycle (right-click reverses),
  and range settings can be stepped or set by clicking along the row.
- **Client commands** — `/merizon` and `/merizon help` show usage; the commands
  toggle or configure modules without opening the settings screen. `/merizon
  modules` lists the module catalog, and `/merizon module <id> on|off` toggles
  any catalogued module. `/merizon fastuse add|remove <item-id>` edits Fast
  Use's selected-item list, and `/merizon sound block|unblock <sound-id>` edits
  Sound Blocker's exact-ID list. Both lists have paginated `list` commands and
  persist in Horizon config files.

The module catalog in `mod/src/core.rs` is Merizon's core registry. It gives
modules stable IDs, categories, metadata, and a single link to their persisted
enabled setting. Horizon supplies hook dispatch and setting persistence.

## Build

Builds run in GitHub Actions on every push to `main`. Each run checks the mod,
runs its unit tests, packages it with Horizon's `cargo-horizon-mod`, compiles the
native library against Horizon's published SDK, and uploads `merizon.hmod`.

The workflow checks out the pinned Horizon source to build `cargo-horizon-mod`,
then packages `mod/` with that tool. Horizon fetches its signed SDK into
`mod/.horizon/sdk`, compiles the native library, and writes `merizon.hmod`.

To build locally, use the SDK revision in `mod/horizon-mod.toml` with Rust 1.99.1.
The optional WebAssembly package also needs Python 3.11+, `rust-src` and the `wasm32-unknown-unknown` target.

```sh
git clone https://github.com/horizon-rust/horizon.git
git -C horizon checkout 0342a42bd8279d6d5ba4b06ef6f3271b797f5667
cargo build --locked --manifest-path horizon/Cargo.toml -p cargo-horizon-mod

cd mod
../horizon/target/debug/cargo-horizon-mod build
cargo test
cd ..
rustup component add rust-src
rustup target add wasm32-unknown-unknown
python3 tools/build_wasm.py horizon/target/debug/cargo-horizon-mod
python3 tools/verify_packages.py horizon/target/debug/cargo-horizon-mod
```

The packaged mod is written to `mod/target/horizon-mod/merizon.hmod`. If you
already have a matching `cargo horizon-mod` installed, `cargo horizon-mod build`
from `mod/` is equivalent.

## Layout

- `mod/` — the Merizon Rust crate, manifest, translations and source.
- `.github/workflows/build.yml` — reproducible GitHub Actions build.

## License

Merizon is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE).
