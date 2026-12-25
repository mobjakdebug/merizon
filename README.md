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

## Running without a native build (including Windows PE 0x014c)

Download the **merizon-wasm** artifact from [Build Merizon](https://github.com/mobjakdebug/merizon/actions/workflows/build.yml)
and unzip it once. Keep the `.hmod` intact. Use a Horizon version with WebAssembly mod support.

1. Close the game. Open the instance menu in Horizon and choose **Open folder**.
2. Move any `merizon.hmod` in `horizon-native-mods/` out of that folder for safekeeping.
   Both packages use the same mod ID. Other enabled native mods can still trigger a native build.
3. Put `merizon-wasm.hmod` in `horizon-mods/`. In `horizon-mods.txt` beside `options.txt`,
   add or update the single line `mod.merizon:true`. Keep your other settings.
4. Start the instance with **Play**. Check **Options → Mods → Merizon** and `/merizon status`.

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
  HighJump, LiquidInteract, Rotation lock, AutoClicker, and FastUse.
- **World/render controls** — client tick timer, client sky time and weather,
  and an option to remove night-vision flicker while the effect is active.
- **Keybinds** — `C` zooms, `M` toggles the minimap (both rebindable in
  Options > Controls under Merizon).
- **Client commands** — `/merizon` and `/merizon help` show usage; the commands
  toggle or configure modules without opening the settings screen. `/merizon
  modules` lists the module catalog, and `/merizon module <id> on|off` toggles
  any catalogued module.

The module catalog in `mod/src/core.rs` is Merizon's core registry. It gives
modules stable IDs, categories, metadata, and a single link to their persisted
enabled setting. Horizon supplies hook dispatch and setting persistence; future
Merizon menus and configuration tools will read this same registry.

## Build

Builds run in GitHub Actions on every push to `main`. Each run checks the mod,
runs its unit tests, packages it with Horizon's `cargo-horizon-mod`, compiles the
native library against Horizon's published SDK, and uploads `merizon.hmod`.

The workflow checks out the pinned Horizon source to build `cargo-horizon-mod`,
then packages `mod/` with that tool. Horizon fetches its signed SDK into
`mod/.horizon/sdk`, compiles the native library, and writes `merizon.hmod`.

To build locally, clone Horizon at the pinned build and use its mod tool:

```sh
git clone https://github.com/horizon-rust/horizon.git
git -C horizon checkout ee172b7b26ebc080a62d0914363e5e3c4de68c84
cargo build --locked --manifest-path horizon/Cargo.toml -p cargo-horizon-mod

cd mod
../horizon/target/debug/cargo-horizon-mod build
cargo test
cd ..
python3 tools/build_wasm.py horizon/target/debug/cargo-horizon-mod
```

The packaged mod is written to `mod/target/horizon-mod/merizon.hmod`. If you
already have a matching `cargo horizon-mod` installed, `cargo horizon-mod build`
from `mod/` is equivalent.

## Layout

- `mod/` — the Merizon Rust crate, manifest, translations and source.
- `.github/workflows/build.yml` — reproducible GitHub Actions build.

## License

Merizon is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE).
