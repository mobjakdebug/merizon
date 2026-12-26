//! Merizon's module catalog and lifecycle metadata.
//!
//! Horizon owns hook dispatch and setting persistence. This layer gives Merizon
//! stable module identities and categories so future menus and config tooling can
//! use the same catalog as the hook implementations.

use mod_api::{ClientHost, ConfigPath, Registrar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Combat,
    Player,
    Movement,
    Render,
    World,
    Misc,
}

impl Category {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Combat => "merizon.category.combat",
            Self::Player => "merizon.category.player",
            Self::Movement => "merizon.category.movement",
            Self::Render => "merizon.category.render",
            Self::World => "merizon.category.world",
            Self::Misc => "merizon.category.misc",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Module {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub category: Category,
    /// Existing Horizon setting used as this module's enabled state.
    pub enabled_setting: &'static str,
    /// Whether this entry corresponds to a Meteor registry module.
    pub meteor: bool,
    pub default_enabled: bool,
}

pub const MODULES: &[Module] = &[
    module(
        "xray",
        "Xray",
        crate::xray::ENABLED,
        "merizon.tooltip.render.xray",
        Render,
        true,
        false,
    ),
    module(
        "zoom",
        "Zoom",
        "zoom.enabled",
        "merizon.setting.zoom.enabled.tooltip",
        Render,
        true,
        true,
    ),
    module(
        "rotation",
        "Rotation",
        "rotation.enabled",
        "merizon.tooltip.rotation.enabled",
        Player,
        true,
        false,
    ),
    module(
        "auto-jump",
        "Auto Jump",
        "movement.auto_jump",
        "merizon.tooltip.movement.auto_jump",
        Movement,
        true,
        false,
    ),
    module(
        "auto-walk",
        "Auto Walk",
        "movement.auto_walk",
        "merizon.tooltip.movement.auto_walk",
        Movement,
        true,
        false,
    ),
    module(
        "parkour",
        "Parkour",
        "movement.parkour",
        "merizon.tooltip.movement.parkour",
        Movement,
        true,
        false,
    ),
    module(
        "high-jump",
        "High Jump",
        "movement.high_jump",
        "merizon.tooltip.movement.high_jump",
        Movement,
        true,
        false,
    ),
    module(
        "spider",
        "Spider",
        "movement.spider",
        "merizon.tooltip.movement.spider",
        Movement,
        true,
        false,
    ),
    module(
        "sprint",
        "Sprint",
        "movement.sprint",
        "merizon.tooltip.movement.sprint",
        Movement,
        true,
        false,
    ),
    module(
        "timer",
        "Timer",
        "world.timer",
        "merizon.tooltip.world.timer",
        World,
        true,
        false,
    ),
    module(
        "time-changer",
        "Time Changer",
        "render.time_changer",
        "merizon.tooltip.render.time_changer",
        Render,
        true,
        false,
    ),
    module(
        "weather-changer",
        "Weather Changer",
        "render.weather_changer",
        "merizon.tooltip.render.weather_changer",
        Render,
        true,
        false,
    ),
    module(
        "auto-clicker",
        "Auto Clicker",
        "player.auto_clicker",
        "merizon.tooltip.player.auto_clicker",
        Player,
        true,
        false,
    ),
    module(
        "fast-use",
        "Fast Use",
        "player.fast_use",
        "merizon.tooltip.player.fast_use",
        Player,
        true,
        false,
    ),
    module(
        "liquid-interact",
        "Liquid Interact",
        "player.liquid_interact",
        "merizon.tooltip.player.liquid_interact",
        Player,
        true,
        false,
    ),
    module(
        "minimap",
        "Minimap",
        "minimap.enabled",
        "merizon.setting.minimap.enabled.tooltip",
        Render,
        false,
        false,
    ),
    module(
        "clear-fog",
        "Clear Fog",
        "fog.enabled",
        "merizon.setting.fog.enabled.tooltip",
        Render,
        false,
        false,
    ),
    module(
        "camera-distance",
        "Camera Distance",
        "camera.distance_enabled",
        "merizon.setting.camera.distance_enabled.tooltip",
        Render,
        false,
        false,
    ),
    module(
        "night-vision-no-flicker",
        "Night Vision No Flicker",
        "render.night_vision_no_flicker",
        "merizon.tooltip.render.night_vision_no_flicker",
        Render,
        false,
        false,
    ),
];

use Category::{Movement, Player, Render, World};

const fn module(
    id: &'static str,
    label: &'static str,
    enabled_setting: &'static str,
    description: &'static str,
    category: Category,
    meteor: bool,
    default_enabled: bool,
) -> Module {
    Module {
        id,
        label,
        description,
        category,
        enabled_setting,
        meteor,
        default_enabled,
    }
}

pub fn get(id: &str) -> Option<&'static Module> {
    MODULES.iter().find(|module| module.id == id)
}

pub fn enabled(host: &dyn mod_api::ClientHost, id: &str) -> Option<bool> {
    let module = get(id)?;
    Some(
        host.setting_bool(module.enabled_setting)
            .unwrap_or(module.default_enabled),
    )
}

pub fn set_enabled(host: &dyn mod_api::ClientHost, id: &str, enabled: bool) -> bool {
    let Some(module) = get(id) else {
        return false;
    };
    host.set_setting(
        crate::config::MOD_ID,
        module.enabled_setting,
        if enabled { "true" } else { "false" },
    );
    true
}

pub fn register_categories(registrar: &mut dyn Registrar) {
    for module in MODULES {
        let _ = registrar.categorize_setting(module.enabled_setting, module.category.label());
    }
}

pub fn save_profile(host: &dyn ClientHost) -> Result<(), String> {
    let path = ConfigPath::new("profile.txt").map_err(|e| e.to_string())?;
    let text = MODULES
        .iter()
        .map(|m| format!("{}={}\n", m.id, enabled(host, m.id).unwrap_or(false)))
        .collect::<String>();
    host.config_files()
        .write(&path, text.as_bytes())
        .map_err(|e| e.to_string())
}

pub fn load_profile(host: &dyn ClientHost) -> Result<(), String> {
    let path = ConfigPath::new("profile.txt").map_err(|e| e.to_string())?;
    let text = String::from_utf8(host.config_files().read(&path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    for line in text.lines() {
        if let Some((id, value)) = line.split_once('=') {
            if let Ok(on) = value.parse::<bool>() {
                set_enabled(host, id, on);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn module_ids_and_enabled_settings_are_unique() {
        let mut ids = BTreeSet::new();
        let mut settings = BTreeSet::new();
        for module in MODULES {
            assert!(ids.insert(module.id), "duplicate module id: {}", module.id);
            assert!(
                settings.insert(module.enabled_setting),
                "duplicate module setting: {}",
                module.enabled_setting
            );
            assert!(!module.label.is_empty());
        }
    }

    #[test]
    fn lookup_is_stable_and_distinguishes_meteor_modules() {
        assert_eq!(
            get("auto-walk").map(|module| module.category),
            Some(Category::Movement)
        );
        assert!(get("zoom").is_some_and(|module| module.meteor));
        assert!(get("minimap").is_some_and(|module| !module.meteor));
        assert!(get("unknown").is_none());
    }
}
