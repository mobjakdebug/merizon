//! Small Meteor player, render and world modules implemented with Horizon hooks.

use mod_api::{
    ClickInput, ClientClickInputEvent, ClientHost, MovementInputEvent, NightVisionScaleEvent,
    SkyEnvironmentEvent, TickTargetMillisEvent,
};

use crate::config;

pub fn movement(host: &dyn ClientHost, event: &mut MovementInputEvent) {
    if config::enabled(host, config::AUTO_WALK_ENABLED) {
        event.forward_key = false;
        event.backward_key = false;
        event.left_key = false;
        event.right_key = false;
        match config::choice(host, config::AUTO_WALK_DIRECTION, 0) {
            1 => event.backward_key = true,
            2 => event.left_key = true,
            3 => event.right_key = true,
            _ => event.forward_key = true,
        }
    }
    if config::enabled(host, config::SPRINT_ENABLED) {
        event.sprint = config::enabled(host, config::SPRINT_STATIONARY)
            || event.forward != 0.0
            || event.strafe != 0.0;
    }
    if !config::enabled(host, config::AUTO_JUMP_ENABLED)
        || !host.local_is_on_ground()
        || event.sneak
    {
        return;
    }
    let moving = event.forward != 0.0 || event.strafe != 0.0;
    match config::choice(host, config::AUTO_JUMP_WHEN, 0) {
        1 if !moving => return,
        2 if !event.sprint => return,
        _ => {}
    }
    // This hook can request a vanilla jump, preserving vanilla's jump physics.
    event.jump = true;
}

pub fn rotation(host: &mut dyn ClientHost) {
    if !config::enabled(host, config::ROTATION_ENABLED) {
        return;
    }
    let Some([yaw, pitch]) = host.local_rotation() else {
        return;
    };
    let yaw = match config::choice(host, config::ROTATION_YAW_MODE, 0) {
        0 => config::number(host, config::ROTATION_YAW, 0.0) as f32,
        1 => ((yaw + 1.0) / 45.0).round() * 45.0,
        _ => yaw,
    };
    let pitch = match config::choice(host, config::ROTATION_PITCH_MODE, 0) {
        0 => config::number(host, config::ROTATION_PITCH, 0.0) as f32,
        1 => ((pitch + 1.0) / 30.0).round() * 30.0,
        _ => pitch,
    };
    let _ = host.set_local_rotation(yaw, pitch);
    let _ = host.set_local_head_yaw(yaw);
    let _ = host.set_local_body_yaw(yaw);
}

pub fn fullbright(host: &dyn ClientHost, event: &mut NightVisionScaleEvent) {
    if config::enabled(host, config::NIGHT_VISION_NO_FLICKER) {
        event.scale = 1.0;
    }
}

pub fn sky(host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
    if config::enabled(host, config::TIME_ENABLED) {
        event.day_time = config::number(host, config::TIME_VALUE, 0.0) as i64;
    }
    if config::enabled(host, config::WEATHER_ENABLED) {
        event.rain = config::number(host, config::WEATHER_RAIN, 0.0) as f32;
        event.thunder = config::number(host, config::WEATHER_THUNDER, 0.0) as f32;
    }
}

pub fn timer(host: &dyn ClientHost, event: &mut TickTargetMillisEvent) {
    if config::enabled(host, config::TIMER_ENABLED) {
        let multiplier = config::number(host, config::TIMER_MULTIPLIER, 1.0).clamp(0.1, 5.0) as f32;
        event.millis /= multiplier;
    }
}

pub fn fast_use(host: &dyn ClientHost, event: &mut ClientClickInputEvent) -> Option<ClickInput> {
    if !config::enabled(host, config::FAST_USE_ENABLED) {
        return None;
    }
    let cooldown = config::number(host, config::FAST_USE_COOLDOWN, 0.0).clamp(0.0, 4.0) as i32;
    let mut input = event.vanilla;
    input.right_click_delay = cooldown;
    input.use_delay = cooldown as u32;
    Some(input)
}

pub fn auto_clicker(
    host: &mut dyn ClientHost,
    counters: &mut [u32; 2],
    held: &mut [bool; 2],
    was_active: &mut bool,
) {
    let active = config::enabled(host, config::AUTO_CLICKER_ENABLED);
    if !active {
        if *was_active {
            for (index, key) in ["key.attack", "key.use"].into_iter().enumerate() {
                if held[index] {
                    let _ = host.set_mapping_down(key, false);
                    held[index] = false;
                }
            }
        }
        *counters = [0; 2];
        *was_active = false;
        return;
    }
    *was_active = true;
    let modes = [
        config::choice(host, config::AUTO_CLICKER_LEFT_MODE, 2),
        config::choice(host, config::AUTO_CLICKER_RIGHT_MODE, 2),
    ];
    let delays = [
        config::number(host, config::AUTO_CLICKER_LEFT_DELAY, 2.0) as u32,
        config::number(host, config::AUTO_CLICKER_RIGHT_DELAY, 2.0) as u32,
    ];
    for (index, key) in ["key.attack", "key.use"].into_iter().enumerate() {
        if modes[index] == 1 {
            let _ = host.set_mapping_down(key, true);
            held[index] = true;
            counters[index] = 0;
        } else {
            if held[index] {
                let _ = host.set_mapping_down(key, false);
                held[index] = false;
            }
            if modes[index] == 2 {
                counters[index] += 1;
                if counters[index] > delays[index] {
                    let _ = host.click_mapping(key);
                    counters[index] = 0;
                }
            } else {
                counters[index] = 0;
            }
        }
    }
}
