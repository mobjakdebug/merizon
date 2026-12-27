//! Merizon: a Horizon-native utility mod.
//!
//! Merizon is a Rust client mod for Horizon's typed mod API. It starts with a
//! Meteor-inspired movement, player, render, and world utilities, alongside
//! Horizon-native minimap and fog controls.
#![deny(unsafe_code)]

pub mod commands;
pub mod config;
pub mod core;
pub mod fog;
pub mod gui;
pub mod minimap;
pub mod utility_modules;
mod xray;
pub mod zoom;

use mod_api::{
    CameraDistanceEvent, CameraOverlayPreEvent, CameraPoseEvent, ClientClickInputEvent, ClientHost,
    ClientPacketSendEvent, ClientTickPostEvent, CommandEvent, EntityOutlineEvent,
    ExtractBlockScreenEffectEvent, Flow, GuiLayerPreEvent, Hooks, InputKeyEvent, LivingFallEvent,
    LivingJumpPowerEvent, LoopContext, Minimap, MinimapEvent, MouseButtonPostEvent,
    MovementInputEvent, NightVisionScaleEvent, PlaySoundEvent, PlayerTurnEvent,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderFogEvent,
    RenderNameTagEvent, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    SettingChangedEvent, SkyEnvironmentEvent, SubmitCustomGeometryEvent, Text,
    TickTargetMillisEvent, Zoom, ZoomEvent,
};
use std::sync::Mutex;

pub const MOD_ID: &str = config::MOD_ID;
pub const VERSION: &str = "0.2.1";
pub const MANIFEST_TOML: &str = include_str!("../horizon-mod.toml");

#[cfg(not(target_arch = "wasm32"))]
pub const BUILT: mod_api::__private::native::BuiltMod = mod_api::__private::native::BuiltMod {
    id: MOD_ID,
    version: VERSION,
    side: mod_api::Side::Client,
};

#[cfg(not(target_arch = "wasm32"))]
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new(MOD_ID, Box::new(Merizon::default()))
}

#[derive(Default)]
pub struct Merizon {
    zoom: zoom::ZoomState,
    clicker: Mutex<ClickerState>,
    fast_use_rules: Mutex<utility_modules::FastUseRules>,
    sound_blocker_rules: Mutex<utility_modules::SoundBlockerRules>,
    menu: gui::MenuState,
    xray_enabled: std::sync::atomic::AtomicBool,
    reverse_step_input: std::sync::atomic::AtomicU8,
    block_selection: Mutex<Option<utility_modules::BlockSelectionTarget>>,
    freecam: Mutex<utility_modules::FreecamState>,
    trigger_armed: Mutex<bool>,
}

#[derive(Default)]
struct ClickerState {
    counters: [u32; 2],
    held: [bool; 2],
    was_active: bool,
}

enum ModuleKeyInput<'a> {
    Keyboard { key: &'a str, modifiers: u32 },
    Mouse { button: i32, modifiers: u32 },
}

fn handle_module_keybinds(host: &mut dyn ClientHost, input: ModuleKeyInput<'_>, pressed: bool) {
    for module in core::MODULES {
        let Some(id) = core::keybind_id(module.id) else {
            continue;
        };
        let matches = match input {
            ModuleKeyInput::Keyboard { key, modifiers } => {
                host.key_mapping_matches(MOD_ID, &id, key, modifiers)
            }
            ModuleKeyInput::Mouse { button, modifiers } => {
                host.key_mapping_matches_mouse(MOD_ID, &id, button, modifiers)
            }
        };
        let mut clicked = false;
        while host.consume_click(MOD_ID, &id) {
            clicked = true;
        }
        if should_toggle_module_keybind(pressed, matches, clicked) {
            let active = core::enabled(host, module.id).unwrap_or(false);
            let next = !active;
            if core::set_enabled(host, module.id, next) {
                let _ = host.chat_line(Text::literal(format!(
                    "Merizon {} {}",
                    module.label,
                    if next { "on" } else { "off" }
                )));
            }
        }
    }
}

fn should_toggle_module_keybind(pressed: bool, matches: bool, clicked: bool) -> bool {
    pressed && matches && clicked
}

#[mod_api::horizon_mod]
impl Hooks for Merizon {
    fn register(&self, reg: &mut dyn Registrar, _: &RegistrationContext) {
        config::register(reg);
        reg.block_part_tag("horizon:class/block", xray::Xray);
    }

    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        commands::register(event);
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        commands::handle(host, event, &self.fast_use_rules, &self.sound_blocker_rules)
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.menu.tick(host);
        utility_modules::freecam_tick(host, &self.freecam);
        utility_modules::load_fast_use_rules(host, &self.fast_use_rules);
        utility_modules::load_sound_blocker_rules(host, &self.sound_blocker_rules);
        utility_modules::rotation(host);
        utility_modules::aim_assist(host);
        if let Ok(mut armed) = self.trigger_armed.lock() {
            utility_modules::trigger_bot(host, &mut armed);
        }
        utility_modules::spider(host);
        utility_modules::fast_climb(host);
        let reverse_step_input = self
            .reverse_step_input
            .load(std::sync::atomic::Ordering::Relaxed);
        utility_modules::reverse_step(
            host,
            reverse_step_input & 1 != 0,
            reverse_step_input & 2 != 0,
        );
        utility_modules::anti_afk(host);
        if let Ok(mut state) = self.clicker.lock() {
            let ClickerState {
                counters,
                held,
                was_active,
            } = &mut *state;
            utility_modules::auto_clicker(host, counters, held, was_active);
        }
        let zoom_clicked = host.consume_click(MOD_ID, config::KEY_ZOOM);
        if zoom_clicked && config::zoom_toggle_mode(host) {
            let active = self.zoom.toggle();
            let _ = host.chat_line(Text::literal(format!(
                "Merizon zoom {}",
                if active { "on" } else { "off" }
            )));
        }

        if host.consume_click(MOD_ID, config::KEY_MINIMAP) {
            let active = !config::minimap_enabled(host);
            config::set_bool(host, config::MINIMAP_ENABLED, active);
            let _ = host.chat_line(Text::literal(format!(
                "Merizon minimap {}",
                if active { "on" } else { "off" }
            )));
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, e: &mut InputKeyEvent<'_>) {
        if e.action == mod_api::KeyAction::Press
            && e.key == "key.keyboard.space"
            && config::enabled(host, config::AIR_JUMP_ENABLED)
            && !host.local_is_on_ground()
            && let Some(player) = host.local_player()
            && let Some([x, _, z]) = player.entity().velocity(host)
        {
            host.set_local_player_velocity([x, 0.42, z]);
        }
        if host.mod_screen().is_none() && !host.is_key_down("key.keyboard.f3") {
            handle_module_keybinds(
                host,
                ModuleKeyInput::Keyboard {
                    key: e.key,
                    modifiers: e.modifiers,
                },
                e.action == mod_api::KeyAction::Press,
            );
        }
        self.menu.input_key(host, e);
    }

    fn mouse_button_post(&self, host: &mut dyn ClientHost, e: &mut MouseButtonPostEvent) {
        if host.mod_screen().is_none() && !host.is_key_down("key.keyboard.f3") {
            handle_module_keybinds(
                host,
                ModuleKeyInput::Mouse {
                    button: e.button,
                    modifiers: e.modifiers,
                },
                e.pressed,
            );
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        self.menu.render(host, e);
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        self.menu.press(h, e)
    }
    fn screen_mouse_button_released_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        self.menu.release(h, e)
    }
    fn screen_mouse_dragged_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        self.menu.drag(h, e)
    }
    fn screen_mouse_scrolled_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        self.menu.scroll(h, e)
    }
    fn screen_key_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        self.menu.key(h, e)
    }
    fn screen_char_typed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        self.menu.char_typed(h, e)
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        let enabled = config::enabled(host, xray::ENABLED);
        if host.local_player().is_some()
            && self
                .xray_enabled
                .swap(enabled, std::sync::atomic::Ordering::Relaxed)
                != enabled
        {
            host.refresh_render_visibility();
        }
        let mut targeting = host.targeting();
        targeting.pick_liquids = host
            .setting_bool(config::LIQUID_INTERACT_ENABLED)
            .unwrap_or(false);
        let _ = host.set_targeting(targeting);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if matches!(event.key, config::ZOOM_ENABLED | config::ZOOM_TOGGLE_MODE)
            && (!config::zoom_enabled(host) || !config::zoom_toggle_mode(host))
        {
            self.zoom.set(false);
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        zoom::active_zoom(&self.zoom, host)
    }

    fn minimap(&self, host: &dyn ClientHost, _: &mut MinimapEvent) -> Option<Minimap> {
        minimap::active_minimap(host)
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        fog::apply(host, event);
    }

    fn camera_distance(&self, host: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        if config::camera_distance_enabled(host) {
            event.distance = config::camera_distance(host) as f32;
        }
    }

    fn camera_overlay_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut CameraOverlayPreEvent<'_>,
    ) -> Flow {
        utility_modules::no_render(host, event);
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn entity_outline(&self, host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        utility_modules::esp(host, event);
    }

    fn extract_block_screen_effect(
        &self,
        host: &dyn ClientHost,
        event: &mut ExtractBlockScreenEffectEvent,
    ) -> Flow {
        utility_modules::no_render_block(host, event);
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn block_highlight(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::BlockHighlightEvent,
    ) -> Flow {
        utility_modules::block_selection(host, event, &self.block_selection);
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn submit_custom_geometry(
        &self,
        _: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        utility_modules::draw_block_selection(event, &self.block_selection);
    }

    fn player_turn(&self, host: &dyn ClientHost, event: &mut PlayerTurnEvent) -> Flow {
        if !utility_modules::freecam_turn(host, event, &self.freecam) {
            utility_modules::no_rotate(host, event);
        }
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        utility_modules::hud_layer(host, event);
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn play_sound(&self, context: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        utility_modules::sound_blocker(context, event, &self.sound_blocker_rules);
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if config::enabled(host, config::FREECAM_ENABLED) {
            utility_modules::freecam_pose(host, event, &self.freecam);
        } else {
            utility_modules::free_look(host, event);
        }
    }

    fn client_packet_send(
        &self,
        host: &dyn ClientHost,
        event: &mut ClientPacketSendEvent<'_>,
    ) -> Flow {
        if config::enabled(host, config::FREECAM_ENABLED)
            && utility_modules::is_player_movement_packet(&event.packet.id.to_string())
        {
            event.cancelled = true;
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_name_tag(&self, host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        utility_modules::name_protect(host, event);
    }

    fn render_hand(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::RenderHandEvent<'_, '_>,
    ) -> Flow {
        utility_modules::hand_view(host, event);
        if event.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn movement_input(&self, host: &dyn ClientHost, event: &mut MovementInputEvent) {
        utility_modules::movement(host, event);
        let moving = event.forward != 0.0 || event.strafe != 0.0;
        let input = u8::from(moving) | (u8::from(event.jump) << 1);
        self.reverse_step_input
            .store(input, std::sync::atomic::Ordering::Relaxed);
    }

    fn living_jump_power(&self, context: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
        if event.kind != "minecraft:player"
            || context
                .setting(MOD_ID, config::HIGH_JUMP_ENABLED)
                .as_deref()
                != Some("true")
        {
            return;
        }
        if let Some(multiplier) = context
            .setting(MOD_ID, config::HIGH_JUMP_MULTIPLIER)
            .and_then(|value| value.parse::<f32>().ok())
        {
            event.power *= multiplier;
        }
    }

    fn living_fall(&self, context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if event.kind == "minecraft:player"
            && context.setting(MOD_ID, config::NO_FALL_ENABLED).as_deref() == Some("true")
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn night_vision_scale(&self, host: &dyn ClientHost, event: &mut NightVisionScaleEvent) {
        utility_modules::fullbright(host, event);
    }

    fn sky_environment(&self, host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        utility_modules::sky(host, event);
    }

    fn tick_target_millis(&self, host: &dyn ClientHost, event: &mut TickTargetMillisEvent) {
        utility_modules::timer(host, event);
    }

    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<mod_api::ClickInput> {
        utility_modules::click_input(host, event, &self.fast_use_rules)
    }
}

#[cfg(test)]
mod keybind_tests {
    use super::should_toggle_module_keybind;

    #[test]
    fn module_keybinds_toggle_only_for_a_matching_queued_press() {
        assert!(should_toggle_module_keybind(true, true, true));
        assert!(!should_toggle_module_keybind(false, true, true));
        assert!(!should_toggle_module_keybind(true, false, true));
        assert!(!should_toggle_module_keybind(true, true, false));
        assert!(!should_toggle_module_keybind(false, false, false));
    }
}
