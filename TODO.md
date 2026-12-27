# Meteor-to-Rust parity checklist

- [x] Replace the Minecraft-style button grid with draggable category windows.
- [x] Preserve Right Shift open/close and Escape close behavior.
- [x] Add Horizon-backed profile save/load commands.
- [x] Add Meteor movement modules `Sneak` and `AirJump` through Horizon input hooks.
- [x] Add render modules `Fullbright`, `No Rain`, `No Thunder` and `No Weather`.
- [x] Add `NoFall` through Horizon's fall-cancellation hook.
- [x] Port source-backed `CameraTweaks`, `NoRender`, `ESP`, and `HandView` behavior through Horizon render hooks.
- [x] Port source-backed `SafeWalk`, `FreeLook`, and `NameProtect` behavior through movement, camera, and name-tag hooks.
- [x] Add behavior-backed catalog entries and Horizon hook implementations for `BreakDelay`, `BlockSelection`, `NoRotate`, `SoundBlocker`, `AntiAFK`, `FastClimb`, `ReverseStep`, a NoRender HUD feature, Aim Assist, Trigger Bot and Freecam; the catalog now has 43 entries.
- [x] Add exact Sound Blocker sound-ID rules persisted in Horizon config files, `/merizon sound list|block|unblock` management, and an IDs-only source mode.
- [x] Port FastUse's All/Some selection, configurable block-item inclusion, and persisted selected-item IDs managed through `/merizon fastuse`.
- [ ] Close remaining hook-surface parity gaps: block-breaking cooldown (BreakDelay), incoming rotation packet edits (NoRotate), and the unported settings/actions of the other partial modules.
- [x] Add a focused module search field with case-insensitive, fuzzy-ranked results and a configurable result count.
- [x] Match Meteor's ranked setting-title results alongside module-title results, applying the configured result limit to each section.
- [x] Add persisted module favorites with star controls in category and search rows, plus a Favorites section when search is empty.
- [x] Check source-backed aliases for the 43 catalog entries; the pinned Meteor constructors declare none, and search accepts module IDs.
- [x] Add a right-click module detail panel with typed setting controls and direct keybind editing.
- [x] Persist draggable category-window positions through Horizon config files.
- [x] Add typed GUI options for window width, module row height, reset spacing, columns per row, and search result count.
- [x] Clip category rows to the screen and support scrolling through each category's module list.
- [x] Register an unbound, in-game toggle key mapping for each catalog module through Horizon Controls.
- [x] Port per-module detail screens and typed setting editors.
- [x] Add persisted favorites to category and search windows.
- [x] Add in-GUI module keybind editing; tabs, HUD, friends, macros and profile UI remain.
- [ ] Improve partial Xray and ESP behavior; BowAimbot and the remaining catalog modules still need implementation.
- [ ] Verify behavior in Minecraft 26.4.1 with the pinned Horizon nightly.

Items are checked only after the corresponding Rust implementation builds and its tests pass.
