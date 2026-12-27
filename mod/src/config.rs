//! Merizon settings, key mappings and translation keys.

use mod_api::{
    ClientHost, KeyConflictContext, KeyRegistration, Registrar, SettingSpec, SettingValue,
};

pub const MOD_ID: &str = "merizon";

pub const ZOOM_ENABLED: &str = "zoom.enabled";
pub const ZOOM_FACTOR: &str = "zoom.factor";
pub const ZOOM_SMOOTH: &str = "zoom.smooth";
pub const ZOOM_TURN: &str = "zoom.turn";
pub const ZOOM_TOGGLE_MODE: &str = "zoom.toggle_mode";

pub const CAMERA_DISTANCE_ENABLED: &str = "camera.distance_enabled";
pub const CAMERA_DISTANCE: &str = "camera.distance";
pub const NO_RENDER_ENABLED: &str = "render.no_render";
pub const NO_RENDER_VIGNETTE: &str = "render.no_render_vignette";
pub const NO_RENDER_EQUIPMENT: &str = "render.no_render_equipment";
pub const NO_RENDER_POWDER_SNOW: &str = "render.no_render_powder_snow";
pub const NO_RENDER_PORTAL: &str = "render.no_render_portal";
pub const NO_RENDER_SPYGLASS: &str = "render.no_render_spyglass";
pub const ESP_ENABLED: &str = "render.esp";
pub const ESP_PLAYERS_ONLY: &str = "render.esp_players_only";
pub const HAND_VIEW_ENABLED: &str = "render.hand_view";
pub const HAND_VIEW_X: &str = "render.hand_view_x";
pub const HAND_VIEW_Y: &str = "render.hand_view_y";
pub const HAND_VIEW_Z: &str = "render.hand_view_z";
pub const HAND_VIEW_PITCH: &str = "render.hand_view_pitch";
pub const HAND_VIEW_YAW: &str = "render.hand_view_yaw";
pub const HAND_VIEW_ROLL: &str = "render.hand_view_roll";
pub const HAND_VIEW_SCALE: &str = "render.hand_view_scale";
pub const NO_RENDER_BLOCK: &str = "render.no_render_block";
pub const NO_RENDER_WATER: &str = "render.no_render_water";
pub const NO_RENDER_FIRE: &str = "render.no_render_fire";
pub const FREE_LOOK_ENABLED: &str = "render.free_look";
pub const FREE_LOOK_YAW: &str = "render.free_look_yaw";
pub const FREE_LOOK_PITCH: &str = "render.free_look_pitch";
pub const NAME_PROTECT_ENABLED: &str = "player.name_protect";
pub const SAFE_WALK_ENABLED: &str = "movement.safe_walk";
pub const SAFE_WALK_EDGE_DISTANCE: &str = "movement.safe_walk_edge_distance";
pub const BREAK_DELAY_ENABLED: &str = "player.break_delay";
pub const BREAK_DELAY_TICKS: &str = "player.break_delay_ticks";
pub const BLOCK_SELECTION_ENABLED: &str = "render.block_selection";
pub const NO_ROTATE_ENABLED: &str = "player.no_rotate";
pub const SOUND_BLOCKER_ENABLED: &str = "misc.sound_blocker";
pub const SOUND_BLOCKER_SOURCE: &str = "misc.sound_blocker_source";
pub const ANTI_AFK_ENABLED: &str = "player.anti_afk";
pub const ANTI_AFK_SPIN_SPEED: &str = "player.anti_afk_spin_speed";
pub const FAST_CLIMB_ENABLED: &str = "movement.fast_climb";
pub const FAST_CLIMB_SPEED: &str = "movement.fast_climb_speed";
pub const REVERSE_STEP_ENABLED: &str = "movement.reverse_step";
pub const REVERSE_STEP_SPEED: &str = "movement.reverse_step_speed";
pub const REVERSE_STEP_DISTANCE: &str = "movement.reverse_step_distance";
pub const NO_CROSSHAIR_ENABLED: &str = "render.no_crosshair";
pub const NO_POTION_ICONS_ENABLED: &str = "render.no_potion_icons";
pub const GUI_WINDOW_WIDTH: &str = "gui.window_width";
pub const GUI_ROW_HEIGHT: &str = "gui.row_height";
pub const GUI_WINDOW_GAP: &str = "gui.window_gap";
pub const GUI_COLUMNS: &str = "gui.columns";
pub const GUI_SEARCH_RESULT_COUNT: &str = "gui.search_result_count";

pub const MINIMAP_ENABLED: &str = "minimap.enabled";
pub const MINIMAP_SIZE: &str = "minimap.size";
pub const MINIMAP_BLOCKS_PER_PIXEL: &str = "minimap.blocks_per_pixel";
pub const MINIMAP_CORNER: &str = "minimap.corner";
pub const MINIMAP_ROTATE: &str = "minimap.rotate";
pub const MINIMAP_ROUND: &str = "minimap.round";

pub const FOG_ENABLED: &str = "fog.enabled";
pub const FOG_DISTANCE: &str = "fog.distance";
pub const ROTATION_ENABLED: &str = "rotation.enabled";
pub const ROTATION_YAW_MODE: &str = "rotation.yaw_mode";
pub const ROTATION_YAW: &str = "rotation.yaw";
pub const ROTATION_PITCH_MODE: &str = "rotation.pitch_mode";
pub const ROTATION_PITCH: &str = "rotation.pitch";
pub const AUTO_JUMP_ENABLED: &str = "movement.auto_jump";
pub const AUTO_JUMP_WHEN: &str = "movement.auto_jump_when";
pub const SPRINT_ENABLED: &str = "movement.sprint";
pub const SPRINT_STATIONARY: &str = "movement.sprint_stationary";
pub const AUTO_WALK_ENABLED: &str = "movement.auto_walk";
pub const AUTO_WALK_DIRECTION: &str = "movement.auto_walk_direction";
pub const PARKOUR_ENABLED: &str = "movement.parkour";
pub const PARKOUR_EDGE_DISTANCE: &str = "movement.parkour_edge_distance";
pub const HIGH_JUMP_ENABLED: &str = "movement.high_jump";
pub const HIGH_JUMP_MULTIPLIER: &str = "movement.high_jump_multiplier";
pub const SPIDER_ENABLED: &str = "movement.spider";
pub const SPIDER_CLIMB_SPEED: &str = "movement.spider_climb_speed";
pub const SNEAK_ENABLED: &str = "movement.sneak";
pub const AIR_JUMP_ENABLED: &str = "movement.air_jump";
pub const NO_FALL_ENABLED: &str = "movement.no_fall";
pub const LIQUID_INTERACT_ENABLED: &str = "player.liquid_interact";
pub const TIMER_ENABLED: &str = "world.timer";
pub const TIMER_MULTIPLIER: &str = "world.timer_multiplier";
pub const TIME_ENABLED: &str = "render.time_changer";
pub const TIME_VALUE: &str = "render.time";
pub const WEATHER_ENABLED: &str = "render.weather_changer";
pub const WEATHER_RAIN: &str = "render.rain";
pub const WEATHER_THUNDER: &str = "render.thunder";
pub const NIGHT_VISION_NO_FLICKER: &str = "render.night_vision_no_flicker";
pub const FULLBRIGHT_ENABLED: &str = "render.fullbright";
pub const NO_RAIN_ENABLED: &str = "render.no_rain";
pub const NO_THUNDER_ENABLED: &str = "render.no_thunder";
pub const NO_WEATHER_ENABLED: &str = "render.no_weather";
pub const AUTO_CLICKER_ENABLED: &str = "player.auto_clicker";
pub const AUTO_CLICKER_LEFT_MODE: &str = "player.auto_clicker_left_mode";
pub const AUTO_CLICKER_LEFT_DELAY: &str = "player.auto_clicker_left_delay";
pub const AUTO_CLICKER_RIGHT_MODE: &str = "player.auto_clicker_right_mode";
pub const AUTO_CLICKER_RIGHT_DELAY: &str = "player.auto_clicker_right_delay";
pub const FAST_USE_ENABLED: &str = "player.fast_use";
pub const FAST_USE_COOLDOWN: &str = "player.fast_use_cooldown";
pub const FAST_USE_MODE: &str = "player.fast_use_mode";
pub const FAST_USE_BLOCKS: &str = "player.fast_use_blocks";
pub const AIM_ASSIST_ENABLED: &str = "combat.aim_assist";
pub const AIM_ASSIST_RANGE: &str = "combat.aim_assist_range";
pub const AIM_ASSIST_FOV: &str = "combat.aim_assist_fov";
pub const AIM_ASSIST_SPEED: &str = "combat.aim_assist_speed";
pub const TRIGGER_BOT_ENABLED: &str = "combat.trigger_bot";
pub const FREECAM_ENABLED: &str = "render.freecam";
pub const FREECAM_SPEED: &str = "render.freecam_speed";
pub const FAST_USE_MODE_OPTIONS: [&str; 2] = [
    "merizon.setting.player.fast_use.all",
    "merizon.setting.player.fast_use.some",
];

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

pub const SOUND_BLOCKER_SOURCE_OPTIONS: [&str; 13] = [
    "merizon.setting.misc.sound_blocker.all",
    "merizon.setting.misc.sound_blocker.master",
    "merizon.setting.misc.sound_blocker.music",
    "merizon.setting.misc.sound_blocker.records",
    "merizon.setting.misc.sound_blocker.weather",
    "merizon.setting.misc.sound_blocker.blocks",
    "merizon.setting.misc.sound_blocker.hostile",
    "merizon.setting.misc.sound_blocker.neutral",
    "merizon.setting.misc.sound_blocker.players",
    "merizon.setting.misc.sound_blocker.ambient",
    "merizon.setting.misc.sound_blocker.voice",
    "merizon.setting.misc.sound_blocker.ui",
    "merizon.setting.misc.sound_blocker.ids_only",
];
pub const SOUND_BLOCKER_IDS_ONLY: usize = SOUND_BLOCKER_SOURCE_OPTIONS.len() - 1;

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

pub fn setting_specs() -> Vec<SettingSpec> {
    let specs = [
        toggle(crate::xray::ENABLED, false),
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
        toggle(NO_RENDER_ENABLED, false),
        toggle(NO_RENDER_VIGNETTE, false),
        toggle(NO_RENDER_EQUIPMENT, false),
        toggle(NO_RENDER_POWDER_SNOW, false),
        toggle(NO_RENDER_PORTAL, false),
        toggle(NO_RENDER_SPYGLASS, false),
        toggle(ESP_ENABLED, false),
        toggle(ESP_PLAYERS_ONLY, true),
        toggle(HAND_VIEW_ENABLED, false),
        range(HAND_VIEW_X, -2.0, 2.0, 0.05, 0.0),
        range(HAND_VIEW_Y, -2.0, 2.0, 0.05, 0.0),
        range(HAND_VIEW_Z, -2.0, 2.0, 0.05, 0.0),
        range(HAND_VIEW_PITCH, -180.0, 180.0, 1.0, 0.0),
        range(HAND_VIEW_YAW, -180.0, 180.0, 1.0, 0.0),
        range(HAND_VIEW_ROLL, -180.0, 180.0, 1.0, 0.0),
        range(HAND_VIEW_SCALE, 0.1, 4.0, 0.05, 1.0),
        toggle(NO_RENDER_BLOCK, false),
        toggle(NO_RENDER_WATER, false),
        toggle(NO_RENDER_FIRE, false),
        toggle(FREE_LOOK_ENABLED, false),
        range(FREE_LOOK_YAW, -360.0, 360.0, 1.0, 0.0),
        range(FREE_LOOK_PITCH, -90.0, 90.0, 1.0, 0.0),
        toggle(NAME_PROTECT_ENABLED, false),
        toggle(SAFE_WALK_ENABLED, false),
        range(SAFE_WALK_EDGE_DISTANCE, 0.0, 0.3, 0.01, 0.0),
        toggle(BREAK_DELAY_ENABLED, false),
        range(BREAK_DELAY_TICKS, 0.0, 5.0, 1.0, 0.0),
        toggle(BLOCK_SELECTION_ENABLED, false),
        toggle(NO_ROTATE_ENABLED, false),
        toggle(SOUND_BLOCKER_ENABLED, false),
        SettingSpec::choice(
            SOUND_BLOCKER_SOURCE,
            "merizon.setting.misc.sound_blocker_source",
            SOUND_BLOCKER_SOURCE_OPTIONS,
            0,
        )
        .tooltip("merizon.tooltip.misc.sound_blocker_source"),
        toggle(ANTI_AFK_ENABLED, false),
        range(ANTI_AFK_SPIN_SPEED, 0.1, 30.0, 0.1, 7.0),
        toggle(FAST_CLIMB_ENABLED, false),
        range(FAST_CLIMB_SPEED, 0.0, 10.0, 0.01, 0.2872),
        toggle(REVERSE_STEP_ENABLED, false),
        range(REVERSE_STEP_SPEED, 0.0, 10.0, 0.1, 3.0),
        range(REVERSE_STEP_DISTANCE, 0.0, 8.0, 0.1, 3.0),
        toggle(NO_CROSSHAIR_ENABLED, false),
        toggle(NO_POTION_ICONS_ENABLED, false),
        range(GUI_WINDOW_WIDTH, 120.0, 240.0, 5.0, 150.0),
        range(GUI_ROW_HEIGHT, 14.0, 30.0, 1.0, 18.0),
        range(GUI_WINDOW_GAP, 0.0, 40.0, 1.0, 12.0),
        range(GUI_COLUMNS, 1.0, 6.0, 1.0, 3.0),
        range(GUI_SEARCH_RESULT_COUNT, 1.0, 12.0, 1.0, 8.0),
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
        toggle(ROTATION_ENABLED, false),
        SettingSpec::choice(
            ROTATION_YAW_MODE,
            "merizon.setting.rotation.yaw_mode",
            [
                "merizon.setting.rotation.simple",
                "merizon.setting.rotation.smart",
                "merizon.setting.rotation.none",
            ],
            0,
        ),
        range(ROTATION_YAW, 0.0, 360.0, 1.0, 0.0),
        SettingSpec::choice(
            ROTATION_PITCH_MODE,
            "merizon.setting.rotation.pitch_mode",
            [
                "merizon.setting.rotation.simple",
                "merizon.setting.rotation.smart",
                "merizon.setting.rotation.none",
            ],
            0,
        ),
        range(ROTATION_PITCH, -90.0, 90.0, 1.0, 0.0),
        toggle(AUTO_JUMP_ENABLED, false),
        SettingSpec::choice(
            AUTO_JUMP_WHEN,
            "merizon.setting.movement.auto_jump_when",
            [
                "merizon.setting.movement.always",
                "merizon.setting.movement.walking",
                "merizon.setting.movement.sprinting",
            ],
            0,
        ),
        toggle(SPRINT_ENABLED, false),
        toggle(SPRINT_STATIONARY, false),
        toggle(AUTO_WALK_ENABLED, false),
        SettingSpec::choice(
            AUTO_WALK_DIRECTION,
            "merizon.setting.movement.auto_walk_direction",
            [
                "merizon.setting.movement.forward",
                "merizon.setting.movement.backward",
                "merizon.setting.movement.left",
                "merizon.setting.movement.right",
            ],
            0,
        ),
        toggle(PARKOUR_ENABLED, false),
        range(PARKOUR_EDGE_DISTANCE, 0.001, 0.1, 0.001, 0.001),
        // Horizon ranges require a finite maximum; Meteor specifies only min(0).
        toggle(HIGH_JUMP_ENABLED, false),
        range(HIGH_JUMP_MULTIPLIER, 0.0, 1000.0, 0.1, 1.0),
        toggle(SPIDER_ENABLED, false),
        range(SPIDER_CLIMB_SPEED, 0.0, 1000.0, 0.01, 0.2),
        toggle(SNEAK_ENABLED, false),
        toggle(AIR_JUMP_ENABLED, false),
        toggle(NO_FALL_ENABLED, false),
        toggle(LIQUID_INTERACT_ENABLED, false),
        toggle(TIMER_ENABLED, false),
        range(TIMER_MULTIPLIER, 0.1, 5.0, 0.1, 1.0),
        toggle(TIME_ENABLED, false),
        range(TIME_VALUE, -20000.0, 20000.0, 100.0, 0.0),
        toggle(WEATHER_ENABLED, false),
        range(WEATHER_RAIN, 0.0, 1.0, 0.05, 0.0),
        range(WEATHER_THUNDER, 0.0, 1.0, 0.05, 0.0),
        toggle(NIGHT_VISION_NO_FLICKER, false),
        toggle(FULLBRIGHT_ENABLED, false),
        toggle(NO_RAIN_ENABLED, false),
        toggle(NO_THUNDER_ENABLED, false),
        toggle(NO_WEATHER_ENABLED, false),
        toggle(AUTO_CLICKER_ENABLED, false),
        SettingSpec::choice(
            AUTO_CLICKER_LEFT_MODE,
            "merizon.setting.player.auto_clicker_mode",
            [
                "merizon.setting.player.disabled",
                "merizon.setting.player.hold",
                "merizon.setting.player.press",
            ],
            2,
        ),
        range(AUTO_CLICKER_LEFT_DELAY, 0.0, 60.0, 1.0, 2.0),
        SettingSpec::choice(
            AUTO_CLICKER_RIGHT_MODE,
            "merizon.setting.player.auto_clicker_mode",
            [
                "merizon.setting.player.disabled",
                "merizon.setting.player.hold",
                "merizon.setting.player.press",
            ],
            2,
        ),
        range(AUTO_CLICKER_RIGHT_DELAY, 0.0, 60.0, 1.0, 2.0),
        toggle(FAST_USE_ENABLED, false),
        SettingSpec::choice(
            FAST_USE_MODE,
            "merizon.setting.player.fast_use_mode",
            FAST_USE_MODE_OPTIONS,
            0,
        )
        .tooltip("merizon.tooltip.player.fast_use_mode"),
        toggle(FAST_USE_BLOCKS, false).tooltip("merizon.tooltip.player.fast_use_blocks"),
        range(FAST_USE_COOLDOWN, 0.0, 4.0, 1.0, 0.0),
        toggle(AIM_ASSIST_ENABLED, false),
        range(AIM_ASSIST_RANGE, 2.0, 8.0, 0.1, 4.5),
        range(AIM_ASSIST_FOV, 1.0, 90.0, 1.0, 25.0),
        range(AIM_ASSIST_SPEED, 0.05, 1.0, 0.05, 0.35),
        toggle(TRIGGER_BOT_ENABLED, false),
        toggle(FREECAM_ENABLED, false),
        range(FREECAM_SPEED, 0.5, 20.0, 0.5, 6.0),
    ];
    specs.into()
}

pub fn register(reg: &mut dyn Registrar) {
    for spec in setting_specs() {
        let _ = reg.register_setting(spec);
    }
    for key in [
        GUI_WINDOW_WIDTH,
        GUI_ROW_HEIGHT,
        GUI_WINDOW_GAP,
        GUI_COLUMNS,
        GUI_SEARCH_RESULT_COUNT,
    ] {
        let _ = reg.categorize_setting(key, "merizon.category.gui");
    }
    for key in [FAST_USE_MODE, FAST_USE_BLOCKS, FAST_USE_COOLDOWN] {
        let _ = reg.categorize_setting(key, "merizon.category.player");
    }
    for key in [AIM_ASSIST_RANGE, AIM_ASSIST_FOV, AIM_ASSIST_SPEED] {
        let _ = reg.categorize_setting(key, "merizon.category.combat");
    }
    let _ = reg.categorize_setting(FREECAM_SPEED, "merizon.category.render");
    crate::core::register_categories(reg);
    let _ = reg.show_setting_when_choice(FAST_USE_BLOCKS, FAST_USE_MODE, SettingValue::Choice(1));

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
    crate::core::register_key_mappings(reg);
}

pub fn set_bool(host: &dyn ClientHost, key: &str, value: bool) {
    host.set_setting(MOD_ID, key, if value { "true" } else { "false" });
}

pub fn set_number(host: &dyn ClientHost, key: &str, value: f64) {
    host.set_setting(MOD_ID, key, &value.to_string());
}

pub fn parkour_edge_distance(host: &dyn ClientHost) -> f64 {
    host.setting_f64(PARKOUR_EDGE_DISTANCE)
        .unwrap_or(0.001)
        .clamp(0.001, 0.1)
}

pub fn spider_climb_speed(host: &dyn ClientHost) -> f64 {
    host.setting_f64(SPIDER_CLIMB_SPEED)
        .unwrap_or(0.2)
        .clamp(0.0, 1000.0)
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

pub fn enabled(host: &dyn ClientHost, key: &str) -> bool {
    host.setting_bool(key).unwrap_or(false)
}
pub fn number(host: &dyn ClientHost, key: &str, default: f64) -> f64 {
    host.setting_f64(key).unwrap_or(default)
}
pub fn choice(host: &dyn ClientHost, key: &str, default: u32) -> u32 {
    host.setting_choice(key).unwrap_or(default)
}
