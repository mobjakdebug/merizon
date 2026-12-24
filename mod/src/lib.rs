//! Merizon: a Horizon-native utility mod.
//!
//! Merizon is a Rust client mod for Horizon's typed mod API. It starts with a
//! small set of self-contained utility modules: hold-to-zoom, a configurable
//! minimap, clear fog, and third-person camera distance.
#![deny(unsafe_code)]

pub mod commands;
pub mod config;
pub mod fog;
pub mod minimap;
pub mod zoom;

use mod_api::{
    CameraDistanceEvent, ClientHost, ClientTickPostEvent, CommandEvent, Flow, Hooks, Minimap,
    MinimapEvent, ModEntry, RegisterClientCommandsEvent, Registrar, RegistrationContext,
    RenderFogEvent, SettingChangedEvent, Side, Text, Zoom, ZoomEvent,
};

pub const MOD_ID: &str = config::MOD_ID;
pub const VERSION: &str = "0.1.0";
pub const MANIFEST_TOML: &str = include_str!("../horizon-mod.toml");

pub const BUILT: mod_api::__private::native::BuiltMod = mod_api::__private::native::BuiltMod {
    id: MOD_ID,
    version: VERSION,
    side: Side::Client,
};

pub fn entry() -> ModEntry {
    ModEntry::new(MOD_ID, Box::new(Merizon::default()))
}

#[derive(Default)]
pub struct Merizon {
    zoom: zoom::ZoomState,
}

#[mod_api::horizon_mod]
impl Hooks for Merizon {
    fn register(&self, reg: &mut dyn Registrar, _: &RegistrationContext) {
        config::register(reg);
    }

    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        commands::register(event);
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        commands::handle(host, event)
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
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
}
