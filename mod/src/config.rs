//! Merizon settings, key mappings and translation keys.

use mod_api::{ClientHost, KeyConflictContext, KeyRegistration, Registrar, SettingSpec};

pub const MOD_ID: &str = "merizon";

pub const ZOOM_ENABLED: &str = "zoom.enabled";
pub const ZOOM_FACTOR: &str = "zoom.factor";
pub const ZOOM_SMOOTH: &str = "zoom.smooth";
pub const ZOOM_TURN: &str = "zoom.turn";
pub const ZOOM_TOGGLE_MODE: &str = "zoom.toggle_mode";

pub const CAMERA_DISTANCE_ENABLED: &str = "camera.distance_enabled";
pub const CAMERA_DISTANCE: &str = "camera.distance";

pub const MINIMAP_ENABLED: &str = "minimap.enabled";
pub const MINIMAP_SIZE: &str = "minimap.size";
pub const MINIMAP_BLOCKS_PER_PIXEL: &str = "minimap.blocks_per_pixel";
pub const MINIMAP_CORNER: &str = "minimap.corner";
pub const MINIMAP_ROTATE: &str = "minimap.rotate";
pub const MINIMAP_ROUND: &str = "minimap.round";

pub const FOG_ENABLED: &str = "fog.enabled";
pub const FOG_DISTANCE: &str = "fog.distance";

pub const KEY_ZOOM: &str = "zoom";
pub const KEY_MINIMAP: &str = "minimap_toggle";

pub const DEFAULT_ZOOM_ENABLED: bool = true;
pub const MIN_ZOOM_FACTOR: f64 = 1.0;
pub const MAX_ZOOM_FACTOR: f64 = 16.0;
pub const DEFAULT_ZOOM_FACTOR: f64 = 4.0;
pub const DEFAULT_ZOOM_SMOOTH: bool = true;
pub const MIN_ZOOM_TURN: f64 = 0.05;
pub const MAX_ZOOM_TURN: f64 = 1.0;
pub const DEFAULT_ZOOM_TURN: f64 = 0.25;
pub const DEFAULT_ZOOM_TOGGLE_MODE: bool = false;

pub const DEFAULT_CAMERA_DISTANCE_ENABLED: bool = false;
pub const MIN_CAMERA_DISTANCE: f64 = 4.0;
pub const MAX_CAMERA_DISTANCE: f64 = 64.0;
pub const DEFAULT_CAMERA_DISTANCE: f64 = 12.0;

pub const DEFAULT_MINIMAP_ENABLED: bool = false;
pub const MIN_MINIMAP_SIZE: f64 = 64.0;
pub const MAX_MINIMAP_SIZE: f64 = 256.0;
pub const DEFAULT_MINIMAP_SIZE: f64 = 128.0;
pub const MIN_MINIMAP_BLOCKS_PER_PIXEL: f64 = 0.5;
pub const MAX_MINIMAP_BLOCKS_PER_PIXEL: f64 = 8.0;
pub const DEFAULT_MINIMAP_BLOCKS_PER_PIXEL: f64 = 2.0;
pub const DEFAULT_MINIMAP_CORNER: u32 = 1;
pub const DEFAULT_MINIMAP_ROTATE: bool = true;
pub const DEFAULT_MINIMAP_ROUND: bool = false;

pub const DEFAULT_FOG_ENABLED: bool = false;
pub const MIN_FOG_DISTANCE: f64 = 128.0;
pub const MAX_FOG_DISTANCE: f64 = 1024.0;
pub const DEFAULT_FOG_DISTANCE: f64 = 1024.0;

pub const MINIMAP_CORNER_OPTIONS: [&str; 4] = [
    "merizon.setting.minimap.corner.top_left",
    "merizon.setting.minimap.corner.top_right",
    "merizon.setting.minimap.corner.bottom_left",
    "merizon.setting.minimap.corner.bottom_right",
];

fn toggle(key: &str, default: bool) -> SettingSpec {
    SettingSpec::toggle(key, format!("merizon.setting.{key}"), default)
        .tooltip(format!("merizon.tooltip.{key}"))
}

fn range(key: &str, min: f64, max: f64, step: f64, default: f64) -> SettingSpec {
    SettingSpec::range(
        key,
        format!("merizon.setting.{key}"),
        min,
        max,
        step,
        default,
    )
    .tooltip(format!("merizon.tooltip.{key}"))
}

pub fn register(reg: &mut dyn Registrar) {
    let specs = [
        toggle(ZOOM_ENABLED, DEFAULT_ZOOM_ENABLED),
        range(
            ZOOM_FACTOR,
            MIN_ZOOM_FACTOR,
            MAX_ZOOM_FACTOR,
            0.5,
            DEFAULT_ZOOM_FACTOR,
        ),
        toggle(ZOOM_SMOOTH, DEFAULT_ZOOM_SMOOTH),
        range(
            ZOOM_TURN,
            MIN_ZOOM_TURN,
            MAX_ZOOM_TURN,
            0.05,
            DEFAULT_ZOOM_TURN,
        ),
        toggle(ZOOM_TOGGLE_MODE, DEFAULT_ZOOM_TOGGLE_MODE),
        toggle(CAMERA_DISTANCE_ENABLED, DEFAULT_CAMERA_DISTANCE_ENABLED),
        range(
            CAMERA_DISTANCE,
            MIN_CAMERA_DISTANCE,
            MAX_CAMERA_DISTANCE,
            1.0,
            DEFAULT_CAMERA_DISTANCE,
        ),
        toggle(MINIMAP_ENABLED, DEFAULT_MINIMAP_ENABLED),
        range(
            MINIMAP_SIZE,
            MIN_MINIMAP_SIZE,
            MAX_MINIMAP_SIZE,
            8.0,
            DEFAULT_MINIMAP_SIZE,
        ),
        range(
            MINIMAP_BLOCKS_PER_PIXEL,
            MIN_MINIMAP_BLOCKS_PER_PIXEL,
            MAX_MINIMAP_BLOCKS_PER_PIXEL,
            0.5,
            DEFAULT_MINIMAP_BLOCKS_PER_PIXEL,
        ),
        SettingSpec::choice(
            MINIMAP_CORNER,
            "merizon.setting.minimap.corner",
            MINIMAP_CORNER_OPTIONS,
            DEFAULT_MINIMAP_CORNER as usize,
        )
        .tooltip("merizon.tooltip.minimap.corner"),
        toggle(MINIMAP_ROTATE, DEFAULT_MINIMAP_ROTATE),
        toggle(MINIMAP_ROUND, DEFAULT_MINIMAP_ROUND),
        toggle(FOG_ENABLED, DEFAULT_FOG_ENABLED),
        range(
            FOG_DISTANCE,
            MIN_FOG_DISTANCE,
            MAX_FOG_DISTANCE,
            64.0,
            DEFAULT_FOG_DISTANCE,
        ),
    ];
    for spec in specs {
        let _ = reg.register_setting(spec);
    }

    for key in [
        KeyRegistration::new(KEY_ZOOM, "key.keyboard.c")
            .label("merizon.key.zoom")
            .category("merizon.key.category")
            .context(KeyConflictContext::InGame),
        KeyRegistration::new(KEY_MINIMAP, "key.keyboard.m")
            .label("merizon.key.minimap")
            .category("merizon.key.category")
            .context(KeyConflictContext::InGame),
    ] {
        reg.register_key_mapping(key);
    }
}

pub fn set_bool(host: &dyn ClientHost, key: &str, value: bool) {
    host.set_setting(MOD_ID, key, if value { "true" } else { "false" });
}

pub fn set_number(host: &dyn ClientHost, key: &str, value: f64) {
    host.set_setting(MOD_ID, key, &value.to_string());
}

pub fn zoom_enabled(host: &dyn ClientHost) -> bool {
    host.setting_bool(ZOOM_ENABLED)
        .unwrap_or(DEFAULT_ZOOM_ENABLED)
}

pub fn zoom_factor(host: &dyn ClientHost) -> f64 {
    host.setting_f64(ZOOM_FACTOR)
        .unwrap_or(DEFAULT_ZOOM_FACTOR)
        .clamp(MIN_ZOOM_FACTOR, MAX_ZOOM_FACTOR)
}

pub fn zoom_smooth(host: &dyn ClientHost) -> bool {
    host.setting_bool(ZOOM_SMOOTH)
        .unwrap_or(DEFAULT_ZOOM_SMOOTH)
}

pub fn zoom_turn(host: &dyn ClientHost) -> f64 {
    host.setting_f64(ZOOM_TURN)
        .unwrap_or(DEFAULT_ZOOM_TURN)
        .clamp(MIN_ZOOM_TURN, MAX_ZOOM_TURN)
}

pub fn zoom_toggle_mode(host: &dyn ClientHost) -> bool {
    host.setting_bool(ZOOM_TOGGLE_MODE)
        .unwrap_or(DEFAULT_ZOOM_TOGGLE_MODE)
}

pub fn camera_distance_enabled(host: &dyn ClientHost) -> bool {
    host.setting_bool(CAMERA_DISTANCE_ENABLED)
        .unwrap_or(DEFAULT_CAMERA_DISTANCE_ENABLED)
}

pub fn camera_distance(host: &dyn ClientHost) -> f64 {
    host.setting_f64(CAMERA_DISTANCE)
        .unwrap_or(DEFAULT_CAMERA_DISTANCE)
        .clamp(MIN_CAMERA_DISTANCE, MAX_CAMERA_DISTANCE)
}

pub fn minimap_enabled(host: &dyn ClientHost) -> bool {
    host.setting_bool(MINIMAP_ENABLED)
        .unwrap_or(DEFAULT_MINIMAP_ENABLED)
}

pub fn minimap_size(host: &dyn ClientHost) -> f64 {
    host.setting_f64(MINIMAP_SIZE)
        .unwrap_or(DEFAULT_MINIMAP_SIZE)
        .clamp(MIN_MINIMAP_SIZE, MAX_MINIMAP_SIZE)
}

pub fn minimap_blocks_per_pixel(host: &dyn ClientHost) -> f64 {
    host.setting_f64(MINIMAP_BLOCKS_PER_PIXEL)
        .unwrap_or(DEFAULT_MINIMAP_BLOCKS_PER_PIXEL)
        .clamp(MIN_MINIMAP_BLOCKS_PER_PIXEL, MAX_MINIMAP_BLOCKS_PER_PIXEL)
}

pub fn minimap_corner(host: &dyn ClientHost) -> u32 {
    host.setting_choice(MINIMAP_CORNER)
        .unwrap_or(DEFAULT_MINIMAP_CORNER)
        .min(MINIMAP_CORNER_OPTIONS.len() as u32 - 1)
}

pub fn minimap_rotate(host: &dyn ClientHost) -> bool {
    host.setting_bool(MINIMAP_ROTATE)
        .unwrap_or(DEFAULT_MINIMAP_ROTATE)
}

pub fn minimap_round(host: &dyn ClientHost) -> bool {
    host.setting_bool(MINIMAP_ROUND)
        .unwrap_or(DEFAULT_MINIMAP_ROUND)
}

pub fn fog_enabled(host: &dyn ClientHost) -> bool {
    host.setting_bool(FOG_ENABLED)
        .unwrap_or(DEFAULT_FOG_ENABLED)
}

pub fn fog_distance(host: &dyn ClientHost) -> f64 {
    host.setting_f64(FOG_DISTANCE)
        .unwrap_or(DEFAULT_FOG_DISTANCE)
        .clamp(MIN_FOG_DISTANCE, MAX_FOG_DISTANCE)
}
