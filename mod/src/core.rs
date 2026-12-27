//! Merizon's module catalog and lifecycle metadata.
//!
//! Horizon owns hook dispatch and setting persistence. This layer gives Merizon
//! stable module identities and categories so future menus and config tooling can
//! use the same catalog as the hook implementations.

use mod_api::{ClientHost, ConfigPath, KeyConflictContext, KeyRegistration, Registrar};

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
        "aim-assist",
        "Aim Assist",
        "combat.aim_assist",
        "merizon.tooltip.combat.aim_assist",
        Combat,
        false,
        false,
    ),
    module(
        "trigger-bot",
        "Trigger Bot",
        "combat.trigger_bot",
        "merizon.tooltip.combat.trigger_bot",
        Combat,
        false,
        false,
    ),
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
        "sneak",
        "Sneak",
        "movement.sneak",
        "merizon.tooltip.movement.sneak",
        Movement,
        true,
        false,
    ),
    module(
        "air-jump",
        "Air Jump",
        "movement.air_jump",
        "merizon.tooltip.movement.air_jump",
        Movement,
        true,
        false,
    ),
    module(
        "no-fall",
        "No Fall",
        "movement.no_fall",
        "merizon.tooltip.movement.no_fall",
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
        "camera-tweaks",
        "Camera Tweaks",
        "camera.distance_enabled",
        "merizon.tooltip.render.camera_tweaks",
        Render,
        true,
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
    module(
        "fullbright",
        "Fullbright",
        "render.fullbright",
        "merizon.tooltip.render.fullbright",
        Render,
        true,
        false,
    ),
    module(
        "no-rain",
        "No Rain",
        "render.no_rain",
        "merizon.tooltip.render.no_rain",
        Render,
        true,
        false,
    ),
    module(
        "no-thunder",
        "No Thunder",
        "render.no_thunder",
        "merizon.tooltip.render.no_thunder",
        Render,
        true,
        false,
    ),
    module(
        "no-weather",
        "No Weather",
        "render.no_weather",
        "merizon.tooltip.render.no_weather",
        Render,
        true,
        false,
    ),
    module(
        "no-render",
        "No Render",
        "render.no_render",
        "merizon.tooltip.render.no_render",
        Render,
        true,
        false,
    ),
    module(
        "esp",
        "ESP",
        "render.esp",
        "merizon.tooltip.render.esp",
        Render,
        true,
        false,
    ),
    module(
        "hand-view",
        "Hand View",
        "render.hand_view",
        "merizon.tooltip.render.hand_view",
        Render,
        true,
        false,
    ),
    module(
        "free-look",
        "Free Look",
        "render.free_look",
        "merizon.tooltip.render.free_look",
        Render,
        true,
        false,
    ),
    module(
        "freecam",
        "Freecam",
        "render.freecam",
        "merizon.tooltip.render.freecam",
        Render,
        true,
        false,
    ),
    module(
        "name-protect",
        "Name Protect",
        "player.name_protect",
        "merizon.tooltip.player.name_protect",
        Player,
        true,
        false,
    ),
    module(
        "safe-walk",
        "Safe Walk",
        "movement.safe_walk",
        "merizon.tooltip.movement.safe_walk",
        Movement,
        true,
        false,
    ),
    module(
        "break-delay",
        "Break Delay",
        "player.break_delay",
        "merizon.tooltip.player.break_delay",
        Player,
        true,
        false,
    ),
    module(
        "block-selection",
        "Block Selection",
        "render.block_selection",
        "merizon.tooltip.render.block_selection",
        Render,
        true,
        false,
    ),
    module(
        "no-rotate",
        "No Rotate",
        "player.no_rotate",
        "merizon.tooltip.player.no_rotate",
        Player,
        true,
        false,
    ),
    module(
        "sound-blocker",
        "Sound Blocker",
        "misc.sound_blocker",
        "merizon.tooltip.misc.sound_blocker",
        Misc,
        true,
        false,
    ),
    module(
        "anti-afk",
        "Anti AFK",
        "player.anti_afk",
        "merizon.tooltip.player.anti_afk",
        Player,
        true,
        false,
    ),
    module(
        "fast-climb",
        "Fast Climb",
        "movement.fast_climb",
        "merizon.tooltip.movement.fast_climb",
        Movement,
        true,
        false,
    ),
    module(
        "reverse-step",
        "Reverse Step",
        "movement.reverse_step",
        "merizon.tooltip.movement.reverse_step",
        Movement,
        true,
        false,
    ),
    module(
        "no-crosshair",
        "No Crosshair",
        "render.no_crosshair",
        "merizon.tooltip.render.no_crosshair",
        Render,
        false,
        false,
    ),
];

use Category::{Combat, Misc, Movement, Player, Render, World};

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

/// Horizon's per-module toggle binding id, stable across catalog ordering changes.
pub fn keybind_id(module_id: &str) -> Option<String> {
    get(module_id).map(|module| format!("toggle_{}", module.id.replace('-', "_")))
}

fn module_key_registration(module: &Module) -> KeyRegistration {
    let id = format!("toggle_{}", module.id.replace('-', "_"));
    let label = format!("merizon.key.toggle.{}", module.id);
    KeyRegistration::new(&id, "key.keyboard.unknown")
        .label(&label)
        .category("merizon.key.category")
        .context(KeyConflictContext::InGame)
}

pub fn register_key_mappings(registrar: &mut dyn Registrar) {
    for module in MODULES {
        registrar.register_key_mapping(module_key_registration(module));
    }
}

/// Whether `key` is a setting that Meteor-style module search should group under `module_id`.
pub fn setting_belongs_to_module(module_id: &str, key: &str) -> bool {
    let (prefixes, exact) = match module_id {
        "aim-assist" => (&["combat.aim_assist"][..], &[][..]),
        "trigger-bot" => (&[][..], &["combat.trigger_bot"][..]),
        "xray" => (&["render.xray"][..], &[][..]),
        "zoom" => (&["zoom."][..], &[][..]),
        "rotation" => (&["rotation."][..], &[][..]),
        "auto-jump" => (&["movement.auto_jump"][..], &[][..]),
        "auto-walk" => (&["movement.auto_walk"][..], &[][..]),
        "parkour" => (&["movement.parkour"][..], &[][..]),
        "high-jump" => (&["movement.high_jump"][..], &[][..]),
        "spider" => (&["movement.spider"][..], &[][..]),
        "sneak" => (&[][..], &["movement.sneak"][..]),
        "air-jump" => (&[][..], &["movement.air_jump"][..]),
        "no-fall" => (&[][..], &["movement.no_fall"][..]),
        "sprint" => (&["movement.sprint"][..], &[][..]),
        "timer" => (&["world.timer"][..], &[][..]),
        "time-changer" => (&[][..], &["render.time_changer", "render.time"][..]),
        "weather-changer" => (
            &[][..],
            &["render.weather_changer", "render.rain", "render.thunder"][..],
        ),
        "auto-clicker" => (&["player.auto_clicker"][..], &[][..]),
        "fast-use" => (&["player.fast_use"][..], &[][..]),
        "liquid-interact" => (&[][..], &["player.liquid_interact"][..]),
        "minimap" => (&["minimap."][..], &[][..]),
        "clear-fog" => (&["fog."][..], &[][..]),
        "camera-tweaks" => (&["camera."][..], &[][..]),
        "night-vision-no-flicker" => (&[][..], &["render.night_vision_no_flicker"][..]),
        "fullbright" => (&[][..], &["render.fullbright"][..]),
        "no-rain" => (&[][..], &["render.no_rain"][..]),
        "no-thunder" => (&[][..], &["render.no_thunder"][..]),
        "no-weather" => (&[][..], &["render.no_weather"][..]),
        "no-render" => (&["render.no_render"][..], &["render.no_potion_icons"][..]),
        "esp" => (&["render.esp"][..], &[][..]),
        "hand-view" => (&["render.hand_view"][..], &[][..]),
        "free-look" => (&["render.free_look"][..], &[][..]),
        "freecam" => (&["render.freecam"][..], &[][..]),
        "name-protect" => (&["player.name_protect"][..], &[][..]),
        "safe-walk" => (&["movement.safe_walk"][..], &[][..]),
        "break-delay" => (&["player.break_delay"][..], &[][..]),
        "block-selection" => (&[][..], &["render.block_selection"][..]),
        "no-rotate" => (&[][..], &["player.no_rotate"][..]),
        "sound-blocker" => (&["misc.sound_blocker"][..], &[][..]),
        "anti-afk" => (&["player.anti_afk"][..], &[][..]),
        "fast-climb" => (&["movement.fast_climb"][..], &[][..]),
        "reverse-step" => (&["movement.reverse_step"][..], &[][..]),
        "no-crosshair" => (&[][..], &["render.no_crosshair"][..]),
        _ => return false,
    };
    exact.contains(&key)
        || prefixes.iter().any(|prefix| {
            if prefix.ends_with('.') {
                key.starts_with(prefix)
            } else {
                key == *prefix
                    || key
                        .strip_prefix(prefix)
                        .is_some_and(|suffix| suffix.starts_with('_') || suffix.starts_with('.'))
            }
        })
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
    let text = serialize_profile(
        MODULES
            .iter()
            .map(|m| (m.id, enabled(host, m.id).unwrap_or(false))),
    );
    host.config_files()
        .write(&path, text.as_bytes())
        .map_err(|e| e.to_string())
}

pub fn load_profile(host: &dyn ClientHost) -> Result<(), String> {
    let path = ConfigPath::new("profile.txt").map_err(|e| e.to_string())?;
    let text = String::from_utf8(host.config_files().read(&path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    for (id, on) in parse_profile(&text) {
        set_enabled(host, id, on);
    }
    Ok(())
}

fn serialize_profile<'a>(entries: impl Iterator<Item = (&'a str, bool)>) -> String {
    entries
        .map(|(id, enabled)| format!("{id}={enabled}\n"))
        .collect()
}

fn parse_profile(text: &str) -> impl Iterator<Item = (&str, bool)> {
    text.lines().filter_map(|line| {
        let (id, value) = line.split_once('=')?;
        Some((id, value.parse::<bool>().ok()?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn module_ids_and_enabled_settings_are_unique() {
        let mut ids = BTreeSet::new();
        let mut settings = BTreeSet::new();
        let mut keybinds = BTreeSet::new();
        for module in MODULES {
            assert!(ids.insert(module.id), "duplicate module id: {}", module.id);
            assert!(
                settings.insert(module.enabled_setting),
                "duplicate module setting: {}",
                module.enabled_setting
            );
            assert!(keybinds.insert(keybind_id(module.id).unwrap()));
            assert!(!module.label.is_empty());
        }
    }

    #[test]
    fn module_keybind_ids_are_stable_and_match_registered_module_ids() {
        assert_eq!(keybind_id("high-jump").as_deref(), Some("toggle_high_jump"));
        assert_eq!(keybind_id("xray").as_deref(), Some("toggle_xray"));
        assert_eq!(keybind_id("not-a-module"), None);
    }

    #[test]
    fn module_key_registrations_are_unbound_in_game_and_have_translations() {
        let translations = include_str!("../assets/merizon/lang/en_us.json");
        assert_eq!(MODULES.len(), 43);
        for module in MODULES {
            let registration = module_key_registration(module);
            assert_eq!(registration.id, keybind_id(module.id).unwrap());
            assert_eq!(registration.key, "key.keyboard.unknown");
            assert_eq!(registration.context, KeyConflictContext::InGame);
            assert!(translations.contains(&format!("\"merizon.key.toggle.{}\"", module.id)));
        }
    }

    #[test]
    fn lookup_is_stable_and_distinguishes_meteor_modules() {
        assert_eq!(
            get("auto-walk").map(|module| module.category),
            Some(Category::Movement)
        );
        assert!(get("zoom").is_some_and(|module| module.meteor));
        assert!(get("freecam").is_some_and(|module| module.meteor));
        assert!(get("aim-assist").is_some_and(|module| !module.meteor));
        assert!(get("trigger-bot").is_some_and(|module| !module.meteor));
        assert!(get("minimap").is_some_and(|module| !module.meteor));
        assert!(get("unknown").is_none());
    }

    #[test]
    fn catalog_contains_43_behavior_backed_entries() {
        assert_eq!(MODULES.len(), 43);
        for id in [
            "aim-assist",
            "trigger-bot",
            "freecam",
            "break-delay",
            "block-selection",
            "no-rotate",
            "sound-blocker",
            "anti-afk",
            "fast-climb",
            "reverse-step",
            "no-crosshair",
        ] {
            assert!(get(id).is_some(), "missing module entry {id}");
        }
    }

    #[test]
    fn registered_module_settings_map_to_their_module_only() {
        let specs = crate::config::setting_specs();
        let fast_use_mode = specs
            .iter()
            .find(|spec| spec.key == crate::config::FAST_USE_MODE)
            .expect("Fast Use mode setting");
        assert!(fast_use_mode.check().is_ok());
        assert_eq!(
            fast_use_mode.default_value(),
            mod_api::SettingValue::Choice(0)
        );
        let fast_use_blocks = specs
            .iter()
            .find(|spec| spec.key == crate::config::FAST_USE_BLOCKS)
            .expect("Fast Use blocks setting");
        assert!(fast_use_blocks.check().is_ok());
        assert!(setting_belongs_to_module(
            "fast-use",
            crate::config::FAST_USE_MODE
        ));
        assert!(setting_belongs_to_module(
            "fast-use",
            crate::config::FAST_USE_BLOCKS
        ));
        for key in [
            crate::config::AIM_ASSIST_RANGE,
            crate::config::AIM_ASSIST_FOV,
            crate::config::AIM_ASSIST_SPEED,
        ] {
            assert!(setting_belongs_to_module("aim-assist", key));
        }
        assert!(setting_belongs_to_module(
            "freecam",
            crate::config::FREECAM_SPEED
        ));
        for module in MODULES {
            assert!(specs.iter().any(|spec| {
                setting_belongs_to_module(module.id, &spec.key)
                    && spec.key == module.enabled_setting
            }));
        }
        assert!(setting_belongs_to_module("weather-changer", "render.rain"));
        assert!(!setting_belongs_to_module("no-rain", "render.rain"));
        assert!(setting_belongs_to_module("time-changer", "render.time"));
        assert!(!setting_belongs_to_module(
            "time-changer",
            "render.time_changer_extra"
        ));
        assert!(!setting_belongs_to_module("zoom", "gui.window_width"));
        for spec in specs.iter().filter(|spec| !spec.key.starts_with("gui.")) {
            let owners = MODULES
                .iter()
                .filter(|module| setting_belongs_to_module(module.id, &spec.key))
                .count();
            assert_eq!(owners, 1, "{} has {owners} module owners", spec.key);
        }
        assert!(setting_belongs_to_module(
            "no-render",
            "render.no_potion_icons"
        ));
    }

    #[test]
    fn profile_round_trip_preserves_module_states() {
        let text = serialize_profile([("xray", true), ("zoom", false)].into_iter());
        assert_eq!(text, "xray=true\nzoom=false\n");
        assert_eq!(
            parse_profile(&text).collect::<Vec<_>>(),
            [("xray", true), ("zoom", false)]
        );
    }

    #[test]
    fn malformed_profile_lines_are_ignored() {
        assert_eq!(
            parse_profile("bad\nxray=maybe\nzoom=true\n").collect::<Vec<_>>(),
            [("zoom", true)]
        );
    }
}
