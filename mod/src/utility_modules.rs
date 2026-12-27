//! Small Meteor player, render and world modules implemented with Horizon hooks.

use mod_api::{
    BlockScreenEffect, CameraOverlay, CameraPoseEvent, ClickInput, ClientClickInputEvent,
    ClientHost, ConfigFileError, ConfigPath, EntityOutlineEvent, EntityRef, GuiLayerPreEvent, Hand,
    Identifier, ItemKey, LoopContext, MovementInputEvent, NightVisionScaleEvent, PlaySoundEvent,
    PlayerTurnEvent, RenderHandEvent, RenderNameTagEvent, SkyEnvironmentEvent, SoundSource,
    SubmitCustomGeometryEvent, TickTargetMillisEvent, WorldDepth, WorldLine, WorldQuad,
};
use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

use crate::config;

pub fn movement(host: &dyn ClientHost, event: &mut MovementInputEvent) {
    if config::enabled(host, config::FREECAM_ENABLED) {
        event.forward = 0.0;
        event.strafe = 0.0;
        event.forward_key = false;
        event.backward_key = false;
        event.left_key = false;
        event.right_key = false;
        event.jump = false;
        event.sneak = false;
        event.sprint = false;
        return;
    }
    if config::enabled(host, config::SNEAK_ENABLED) {
        event.sneak = true;
    }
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
    safe_walk(host, event);
    parkour(host, event);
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

#[derive(Default)]
pub struct FreecamState {
    active: bool,
    owner: Option<EntityRef>,
    player_anchor: Option<[f64; 3]>,
    position: Option<[f64; 3]>,
    yaw: f32,
    pitch: f32,
    last_millis: u64,
}

pub fn freecam_turn(
    host: &dyn ClientHost,
    event: &mut PlayerTurnEvent,
    state: &Mutex<FreecamState>,
) -> bool {
    if !config::enabled(host, config::FREECAM_ENABLED) {
        return false;
    }
    let Some(owner) = host.local_player().map(|player| player.entity()) else {
        return false;
    };
    let Ok(mut state) = state.lock() else {
        return false;
    };
    if !state.active || state.owner != Some(owner) {
        *state = FreecamState::default();
        state.player_anchor = owner.position(host);
        if let Some([yaw, pitch]) = host.local_rotation() {
            state.yaw = yaw;
            state.pitch = pitch;
        }
        state.owner = Some(owner);
        state.active = true;
    }
    state.yaw += (event.xo * 0.15) as f32;
    state.pitch = (state.pitch + (event.yo * 0.15) as f32).clamp(-90.0, 90.0);
    event.cancelled = true;
    true
}

pub fn freecam_pose(
    host: &dyn ClientHost,
    event: &mut CameraPoseEvent<'_>,
    state: &Mutex<FreecamState>,
) {
    if !config::enabled(host, config::FREECAM_ENABLED) {
        if let Ok(mut state) = state.lock() {
            *state = FreecamState::default();
        }
        return;
    }
    let Some(owner) = host.local_player().map(|player| player.entity()) else {
        if let Ok(mut state) = state.lock() {
            *state = FreecamState::default();
        }
        return;
    };
    let Ok(mut state) = state.lock() else {
        return;
    };
    if !state.active || state.owner != Some(owner) {
        *state = FreecamState::default();
        state.active = true;
        state.owner = Some(owner);
        state.player_anchor = owner.position(host);
        state.position = Some(*event.position);
        state.yaw = event.yaw;
        state.pitch = event.pitch;
        state.last_millis = host.millis();
    }
    if let Some(position) = state.position {
        *event.position = position;
    }
    event.yaw = state.yaw;
    event.pitch = state.pitch;
}

pub fn freecam_tick(host: &mut dyn ClientHost, state: &Mutex<FreecamState>) {
    if !config::enabled(host, config::FREECAM_ENABLED) || host.is_paused() {
        if !config::enabled(host, config::FREECAM_ENABLED)
            && let Ok(mut state) = state.lock()
        {
            *state = FreecamState::default();
        }
        return;
    }
    let Some(owner) = host.local_player().map(|player| player.entity()) else {
        if let Ok(mut state) = state.lock() {
            *state = FreecamState::default();
        }
        return;
    };
    let Ok(mut state) = state.lock() else {
        return;
    };
    if !state.active || state.owner != Some(owner) {
        *state = FreecamState::default();
        state.owner = Some(owner);
        state.player_anchor = owner.position(host);
        state.active = true;
        if let Some([yaw, pitch]) = host.local_rotation() {
            state.yaw = yaw;
            state.pitch = pitch;
        }
    }
    if state.position.is_none() {
        if let Some(position) = host.camera().map(|camera| camera.position) {
            state.position = Some(position);
        } else {
            return;
        }
        state.last_millis = host.millis();
        return;
    }
    let now = host.millis();
    let elapsed = now.saturating_sub(state.last_millis).min(100) as f64 / 1000.0;
    state.last_millis = now;
    if let Some(anchor) = state.player_anchor {
        let _ = host.set_local_player_position(anchor);
        host.set_local_player_velocity([0.0; 3]);
        host.set_local_player_on_ground(true);
    }
    let is_down = |mapping| {
        host.mapping_physical_down(mapping)
            .ok()
            .flatten()
            .unwrap_or(false) as i8
    };
    let movement = freecam_delta(
        is_down("key.forward") - is_down("key.back"),
        is_down("key.right") - is_down("key.left"),
        is_down("key.jump") - is_down("key.sneak"),
        state.yaw,
        state.pitch,
        config::number(host, config::FREECAM_SPEED, 6.0).clamp(0.5, 20.0),
        elapsed,
    );
    if let Some(position) = state.position.as_mut() {
        for axis in 0..3 {
            position[axis] += movement[axis];
        }
    }
}

fn freecam_delta(
    forward: i8,
    strafe: i8,
    vertical: i8,
    yaw: f32,
    pitch: f32,
    speed: f64,
    seconds: f64,
) -> [f64; 3] {
    if forward == 0 && strafe == 0 && vertical == 0 {
        return [0.0; 3];
    }
    let yaw = f64::from(yaw).to_radians();
    let pitch = f64::from(pitch).to_radians();
    let forward_vector = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    let right_vector = [yaw.cos(), 0.0, yaw.sin()];
    let mut movement = [
        f64::from(forward) * forward_vector[0] + f64::from(strafe) * right_vector[0],
        f64::from(forward) * forward_vector[1] + f64::from(vertical),
        f64::from(forward) * forward_vector[2] + f64::from(strafe) * right_vector[2],
    ];
    let length = movement
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();
    if length > 0.0 {
        for component in &mut movement {
            *component *= speed * seconds / length;
        }
    }
    movement
}

pub fn is_player_movement_packet(packet_id: &str) -> bool {
    packet_id.starts_with("minecraft:move_player_")
}

pub fn aim_assist(host: &mut dyn ClientHost) {
    if !config::enabled(host, config::AIM_ASSIST_ENABLED)
        || config::enabled(host, config::FREECAM_ENABLED)
    {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let local = player.entity();
    let Some(level) = local.level(host) else {
        return;
    };
    let Some(eye) = local.eye_position(host) else {
        return;
    };
    let range = config::number(host, config::AIM_ASSIST_RANGE, 4.5).clamp(2.0, 8.0);
    let Some(candidates) = level.entities_in(
        host,
        [eye[0] - range, eye[1] - range, eye[2] - range],
        [eye[0] + range, eye[1] + range, eye[2] + range],
    ) else {
        return;
    };
    let Some([current_yaw, current_pitch]) = host.local_rotation() else {
        return;
    };
    let fov = config::number(host, config::AIM_ASSIST_FOV, 25.0).clamp(1.0, 90.0);
    let target = candidates
        .into_iter()
        .filter(|entity| *entity != local)
        .filter(|entity| entity.is_alive(host) == Some(true))
        .filter(|entity| host.client_living_snapshot(*entity).is_some())
        .filter_map(|entity| {
            let position = entity.eye_position(host)?;
            if level.line_of_sight(host, eye, position) == Some(false) {
                return None;
            }
            let distance = ((position[0] - eye[0]).powi(2)
                + (position[1] - eye[1]).powi(2)
                + (position[2] - eye[2]).powi(2))
            .sqrt();
            if distance > range {
                return None;
            }
            let [yaw, pitch] = aim_angles(eye, position)?;
            let yaw_delta = wrap_degrees(yaw - current_yaw);
            let pitch_delta = pitch - current_pitch;
            let angular_distance = f64::from(yaw_delta).hypot(f64::from(pitch_delta));
            (angular_distance <= fov).then_some((angular_distance, yaw_delta, pitch_delta))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0));
    let Some((_, yaw_delta, pitch_delta)) = target else {
        return;
    };
    let speed = config::number(host, config::AIM_ASSIST_SPEED, 0.35).clamp(0.05, 1.0) as f32;
    let yaw = current_yaw + yaw_delta * speed;
    let pitch = (current_pitch + pitch_delta * speed).clamp(-90.0, 90.0);
    let _ = host.set_local_rotation(yaw, pitch);
    let _ = host.set_local_head_yaw(yaw);
}

fn aim_angles(from: [f64; 3], to: [f64; 3]) -> Option<[f32; 2]> {
    let [x, y, z] = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let horizontal = x.hypot(z);
    if !horizontal.is_finite() || !y.is_finite() || (horizontal == 0.0 && y == 0.0) {
        return None;
    }
    Some([
        (-x).atan2(z).to_degrees() as f32,
        -y.atan2(horizontal).to_degrees() as f32,
    ])
}

fn wrap_degrees(value: f32) -> f32 {
    (value + 180.0).rem_euclid(360.0) - 180.0
}

pub fn trigger_bot(host: &mut dyn ClientHost, armed: &mut bool) {
    if !config::enabled(host, config::TRIGGER_BOT_ENABLED)
        || config::enabled(host, config::FREECAM_ENABLED)
    {
        *armed = true;
        return;
    }
    let charged = host
        .local_attack_strength_scale(1.0)
        .is_some_and(|strength| strength >= 0.99);
    if !charged || !host.crosshair_living() {
        *armed = true;
        return;
    }
    if *armed && host.click_mapping("key.attack").is_ok() {
        *armed = false;
    }
}

#[derive(Debug)]
pub struct TriggerBotState {
    armed: bool,
}

impl Default for TriggerBotState {
    fn default() -> Self {
        Self { armed: true }
    }
}

impl TriggerBotState {
    pub fn tick(&mut self, host: &mut dyn ClientHost) {
        trigger_bot(host, &mut self.armed);
    }
}

fn safe_walk(host: &dyn ClientHost, event: &mut MovementInputEvent) {
    if !config::enabled(host, config::SAFE_WALK_ENABLED)
        || !host.local_is_on_ground()
        || (event.forward == 0.0 && event.strafe == 0.0)
    {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(bounds) = player.entity().bounding_box(host) else {
        return;
    };
    let Some([yaw, _]) = host.local_rotation() else {
        return;
    };
    let radians = f64::from(yaw).to_radians();
    let dx = f64::from(event.strafe) * radians.cos() - f64::from(event.forward) * radians.sin();
    let dz = f64::from(event.forward) * radians.cos() + f64::from(event.strafe) * radians.sin();
    let length = (dx * dx + dz * dz).sqrt();
    if length == 0.0 {
        return;
    }
    let step = 0.25 / length;
    let offset = [dx * step, 0.0, dz * step];
    let predicted = [
        [
            bounds[0][0] + offset[0],
            bounds[0][1],
            bounds[0][2] + offset[2],
        ],
        [
            bounds[1][0] + offset[0],
            bounds[1][1],
            bounds[1][2] + offset[2],
        ],
    ];
    if !has_support_from(
        predicted,
        config::number(host, config::SAFE_WALK_EDGE_DISTANCE, 0.0),
        |pos| host.block_collision(pos),
    ) {
        event.forward = 0.0;
        event.strafe = 0.0;
        event.forward_key = false;
        event.backward_key = false;
        event.left_key = false;
        event.right_key = false;
        event.sprint = false;
    }
}

pub fn spider(host: &mut dyn ClientHost) {
    if !config::enabled(host, config::SPIDER_ENABLED) {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let entity = player.entity();
    if !player
        .collision_flags(host)
        .is_some_and(|flags| flags.horizontal)
    {
        return;
    }
    let Some([x, y, z]) = entity.velocity(host) else {
        return;
    };
    if !should_spider_climb(y) {
        return;
    }
    host.set_local_player_velocity([x, config::spider_climb_speed(host), z]);
}

pub fn fast_climb(host: &mut dyn ClientHost) {
    if !config::enabled(host, config::FAST_CLIMB_ENABLED) {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    if !living.is_climbing(host).unwrap_or(false) {
        return;
    }
    if !player
        .collision_flags(host)
        .is_some_and(|flags| flags.horizontal)
        && !living.is_jumping(host).unwrap_or(false)
    {
        return;
    }
    let Some([x, y, z]) = player.entity().velocity(host) else {
        return;
    };
    let speed = config::number(host, config::FAST_CLIMB_SPEED, 0.2872).clamp(0.0, 10.0);
    if y < speed {
        host.set_local_player_velocity([x, speed, z]);
    }
}

pub fn reverse_step(host: &mut dyn ClientHost, moving: bool, jumping: bool) {
    if !config::enabled(host, config::REVERSE_STEP_ENABLED)
        || !moving
        || jumping
        || !host.local_is_on_ground()
        || host.local_is_swimming()
        || host.local_is_fall_flying()
    {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(bounds) = player.entity().bounding_box(host) else {
        return;
    };
    let distance = config::number(host, config::REVERSE_STEP_DISTANCE, 3.0).clamp(0.0, 8.0);
    let lowered = [
        [bounds[0][0], bounds[0][1] - distance, bounds[0][2]],
        [bounds[1][0], bounds[1][1] - distance, bounds[1][2]],
    ];
    if !has_collision(host, lowered) {
        return;
    }
    let Some([x, _, z]) = player.entity().velocity(host) else {
        return;
    };
    let speed = config::number(host, config::REVERSE_STEP_SPEED, 3.0).clamp(0.0, 10.0);
    host.set_local_player_velocity([x, -speed, z]);
}

fn has_collision(host: &dyn ClientHost, bounds: [[f64; 3]; 2]) -> bool {
    let start = bounds[0].map(|value| value.floor() as i32);
    let end = bounds[1].map(|value| value.floor() as i32);
    for x in start[0]..=end[0] {
        for y in start[1]..=end[1] {
            for z in start[2]..=end[2] {
                let pos = [x, y, z];
                if host
                    .block_collision(pos)
                    .into_iter()
                    .any(|shape| collision_intersects(bounds[0], bounds[1], pos, shape))
                {
                    return true;
                }
            }
        }
    }
    false
}

fn should_spider_climb(vertical_velocity: f64) -> bool {
    vertical_velocity < 0.2
}

fn parkour(host: &dyn ClientHost, event: &mut MovementInputEvent) {
    if !config::enabled(host, config::PARKOUR_ENABLED)
        || event.jump
        || event.sneak
        || !host.local_is_on_ground()
    {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(bounds) = player.entity().bounding_box(host) else {
        return;
    };
    if !has_support_from(bounds, config::parkour_edge_distance(host), |pos| {
        host.block_collision(pos)
    }) {
        event.jump = true;
    }
}

fn collision_intersects(min: [f64; 3], max: [f64; 3], pos: [i32; 3], shape: [f64; 6]) -> bool {
    (0..3).all(|axis| {
        let block_min = f64::from(pos[axis]) + shape[axis];
        let block_max = f64::from(pos[axis]) + shape[axis + 3];
        min[axis] < block_max && max[axis] > block_min
    })
}

fn has_support_from<F>(bounds: [[f64; 3]; 2], edge: f64, mut collisions: F) -> bool
where
    F: FnMut([i32; 3]) -> Vec<[f64; 6]>,
{
    let min = [bounds[0][0] + edge, bounds[0][1] - 0.5, bounds[0][2] + edge];
    let max = [bounds[1][0] - edge, bounds[1][1] - 0.5, bounds[1][2] - edge];
    if (0..3).any(|axis| min[axis] >= max[axis]) {
        return false;
    }
    let start = min.map(|value| value.floor() as i32);
    let end = max.map(|value| value.floor() as i32);
    for x in start[0]..=end[0] {
        for y in start[1]..=end[1] {
            for z in start[2]..=end[2] {
                let pos = [x, y, z];
                if collisions(pos)
                    .into_iter()
                    .any(|shape| collision_intersects(min, max, pos, shape))
                {
                    return true;
                }
            }
        }
    }
    false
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
    if config::enabled(host, config::NIGHT_VISION_NO_FLICKER)
        || config::enabled(host, config::FULLBRIGHT_ENABLED)
    {
        event.scale = 1.0;
    }
}

pub fn no_render(host: &dyn ClientHost, event: &mut mod_api::CameraOverlayPreEvent<'_>) {
    if !config::enabled(host, config::NO_RENDER_ENABLED) {
        return;
    }
    let disabled = match event.overlay {
        CameraOverlay::Vignette => config::NO_RENDER_VIGNETTE,
        CameraOverlay::Equipment => config::NO_RENDER_EQUIPMENT,
        CameraOverlay::PowderSnow => config::NO_RENDER_POWDER_SNOW,
        CameraOverlay::Portal => config::NO_RENDER_PORTAL,
        CameraOverlay::Spyglass => config::NO_RENDER_SPYGLASS,
        _ => return,
    };
    if config::enabled(host, disabled) {
        event.cancelled = true;
    }
}

pub fn no_render_block(host: &dyn ClientHost, event: &mut mod_api::ExtractBlockScreenEffectEvent) {
    if !config::enabled(host, config::NO_RENDER_ENABLED) {
        return;
    }
    let disabled = match event.effect {
        BlockScreenEffect::Block => config::NO_RENDER_BLOCK,
        BlockScreenEffect::Water => config::NO_RENDER_WATER,
        BlockScreenEffect::Fire => config::NO_RENDER_FIRE,
    };
    if config::enabled(host, disabled) {
        event.cancelled = true;
    }
}

pub fn no_rotate(host: &dyn ClientHost, event: &mut PlayerTurnEvent) {
    if config::enabled(host, config::NO_ROTATE_ENABLED) {
        event.cancelled = true;
    }
}

#[derive(Debug)]
pub struct BlockSelectionTarget {
    pos: [i32; 3],
    shapes: Vec<[f64; 6]>,
}

pub fn block_selection(
    host: &dyn ClientHost,
    event: &mut mod_api::BlockHighlightEvent,
    target: &Mutex<Option<BlockSelectionTarget>>,
) {
    if !config::enabled(host, config::BLOCK_SELECTION_ENABLED) {
        if let Ok(mut target) = target.lock() {
            *target = None;
        }
        return;
    }
    let shapes = host.block_collision(event.pos);
    if shapes.is_empty() {
        if let Ok(mut target) = target.lock() {
            *target = None;
        }
        return;
    }
    if let Ok(mut target) = target.lock() {
        *target = Some(BlockSelectionTarget {
            pos: event.pos,
            shapes,
        });
    }
    event.cancelled = true;
}

pub fn draw_block_selection(
    event: &mut SubmitCustomGeometryEvent<'_>,
    target: &Mutex<Option<BlockSelectionTarget>>,
) {
    let Some(target) = target.lock().ok().and_then(|mut target| target.take()) else {
        return;
    };

    let mut lines = Vec::with_capacity(target.shapes.len() * 12);
    let mut quads = Vec::with_capacity(target.shapes.len() * 6);
    for shape in target.shapes {
        let (shape_lines, shape_quads) = block_shape_geometry(target.pos, shape);
        lines.extend(shape_lines);
        quads.extend(shape_quads);
    }
    let _ = event.draw.lines(&lines);
    let _ = event.draw.quads(&quads);
}

fn block_shape_geometry(pos: [i32; 3], shape: [f64; 6]) -> (Vec<WorldLine>, Vec<WorldQuad>) {
    let min = [
        f64::from(pos[0]) + shape[0],
        f64::from(pos[1]) + shape[1],
        f64::from(pos[2]) + shape[2],
    ];
    let max = [
        f64::from(pos[0]) + shape[3],
        f64::from(pos[1]) + shape[4],
        f64::from(pos[2]) + shape[5],
    ];
    let corners = [
        [min[0], min[1], min[2]],
        [max[0], min[1], min[2]],
        [max[0], max[1], min[2]],
        [min[0], max[1], min[2]],
        [min[0], min[1], max[2]],
        [max[0], min[1], max[2]],
        [max[0], max[1], max[2]],
        [min[0], max[1], max[2]],
    ];
    let lines = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ]
    .map(|(from, to)| {
        WorldLine::new(
            corners[from],
            corners[to],
            0xFFFF_FFFF,
            1.5,
            WorldDepth::Tested,
        )
    })
    .to_vec();
    let quads = [
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
        [0, 1, 2, 3],
        [4, 5, 6, 7],
    ]
    .map(|face| {
        WorldQuad::new(
            face.map(|corner| corners[corner]),
            0x32FF_FFFF,
            WorldDepth::Tested,
        )
    })
    .to_vec();
    (lines, quads)
}

pub fn hud_layer(host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) {
    if (event.layer == "minecraft:crosshair" && config::enabled(host, config::NO_CROSSHAIR_ENABLED))
        || (config::enabled(host, config::NO_RENDER_ENABLED)
            && event.layer == "minecraft:effects"
            && config::enabled(host, config::NO_POTION_ICONS_ENABLED))
    {
        event.cancelled = true;
    }
}

#[derive(Default)]
pub struct FastUseRules {
    loaded: bool,
    ids: BTreeSet<String>,
    item_keys: HashSet<ItemKey>,
}

pub fn load_fast_use_rules(host: &dyn ClientHost, rules: &Mutex<FastUseRules>) {
    let Ok(mut rules) = rules.lock() else {
        return;
    };
    if rules.loaded {
        return;
    }
    let Ok(path) = ConfigPath::new("fast_use_items.txt") else {
        return;
    };
    let bytes = match host.config_files().read(&path) {
        Ok(bytes) => bytes,
        Err(ConfigFileError::NotFound) => {
            rules.loaded = true;
            return;
        }
        Err(_) => return,
    };
    let ids = parse_item_ids(&String::from_utf8_lossy(&bytes));
    rules.item_keys = ids
        .iter()
        .filter_map(|id| Identifier::parse(id).ok())
        .filter_map(|id| host.item_key(&id))
        .collect();
    rules.ids = ids;
    rules.loaded = true;
}

pub fn fast_use_item_ids(rules: &Mutex<FastUseRules>) -> Vec<String> {
    rules
        .lock()
        .map(|rules| rules.ids.iter().cloned().collect())
        .unwrap_or_default()
}

pub fn fast_use_rules_loaded(rules: &Mutex<FastUseRules>) -> bool {
    rules.lock().is_ok_and(|rules| rules.loaded)
}

pub fn update_fast_use_item(
    host: &dyn ClientHost,
    rules: &Mutex<FastUseRules>,
    item_id: &str,
    selected: bool,
) -> Result<bool, String> {
    let item = Identifier::parse(item_id)
        .map_err(|_| format!("Invalid item id {item_id:?}; use namespace:path"))?;
    let item_key = host.item_key(&item);
    if selected && item_key.is_none() {
        return Err(format!("Unknown item id {item_id:?}"));
    }
    let item_id = item.to_string();
    load_fast_use_rules(host, rules);
    let mut guard = rules
        .lock()
        .map_err(|_| "Fast Use item list is unavailable".to_owned())?;
    if !guard.loaded {
        return Err("Could not read fast_use_items.txt; no changes were saved".to_owned());
    }
    let mut ids = guard.ids.clone();
    let mut item_keys = guard.item_keys.clone();
    let changed = if selected {
        if let Some(item_key) = item_key {
            item_keys.insert(item_key);
        }
        ids.insert(item_id)
    } else {
        if let Some(item_key) = item_key {
            item_keys.remove(&item_key);
        }
        ids.remove(&item_id)
    };
    if !changed {
        return Ok(false);
    }
    let path = ConfigPath::new("fast_use_items.txt").map_err(|error| error.to_string())?;
    let text = serialize_ids(&ids);
    host.config_files()
        .write(&path, text.as_bytes())
        .map_err(|error| error.to_string())?;
    guard.ids = ids;
    guard.item_keys = item_keys;
    Ok(true)
}

fn parse_item_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| Identifier::parse(line.trim()).ok())
        .map(|id| id.to_string())
        .collect()
}

#[derive(Default)]
pub struct SoundBlockerRules {
    loaded: bool,
    ids: BTreeSet<String>,
}

pub fn load_sound_blocker_rules(host: &dyn ClientHost, rules: &Mutex<SoundBlockerRules>) {
    let Ok(mut rules) = rules.lock() else {
        return;
    };
    if rules.loaded {
        return;
    }
    let Ok(path) = ConfigPath::new("sounds.txt") else {
        return;
    };
    let bytes = match host.config_files().read(&path) {
        Ok(bytes) => bytes,
        Err(ConfigFileError::NotFound) => {
            rules.loaded = true;
            return;
        }
        Err(_) => return,
    };
    rules.ids = parse_sound_ids(&String::from_utf8_lossy(&bytes));
    rules.loaded = true;
}

pub fn update_sound_blocker_rule(
    host: &dyn ClientHost,
    rules: &Mutex<SoundBlockerRules>,
    sound: &str,
    blocked: bool,
) -> Result<bool, String> {
    let sound = Identifier::parse(sound)
        .map_err(|_| format!("Invalid sound id {sound:?}; use namespace:path"))?
        .to_string();
    load_sound_blocker_rules(host, rules);
    let mut guard = rules
        .lock()
        .map_err(|_| "Sound Blocker list is unavailable".to_owned())?;
    if !guard.loaded {
        return Err("Could not read sounds.txt; no changes were saved".to_owned());
    }
    let mut ids = guard.ids.clone();
    let changed = if blocked {
        ids.insert(sound)
    } else {
        ids.remove(&sound)
    };
    if !changed {
        return Ok(false);
    }
    let path = ConfigPath::new("sounds.txt").map_err(|error| error.to_string())?;
    let text = serialize_ids(&ids);
    host.config_files()
        .write(&path, text.as_bytes())
        .map_err(|error| error.to_string())?;
    guard.ids = ids;
    Ok(true)
}

pub fn sound_blocker_ids(rules: &Mutex<SoundBlockerRules>) -> Vec<String> {
    rules
        .lock()
        .map(|rules| rules.ids.iter().cloned().collect())
        .unwrap_or_default()
}

pub fn sound_blocker_rules_loaded(rules: &Mutex<SoundBlockerRules>) -> bool {
    rules.lock().is_ok_and(|rules| rules.loaded)
}

pub fn sound_blocker(
    context: &dyn LoopContext,
    event: &mut PlaySoundEvent<'_>,
    rules: &Mutex<SoundBlockerRules>,
) {
    if context
        .setting(crate::MOD_ID, config::SOUND_BLOCKER_ENABLED)
        .as_deref()
        != Some("true")
    {
        return;
    }
    let source = context
        .setting(crate::MOD_ID, config::SOUND_BLOCKER_SOURCE)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let id_matches = event.sound.as_ref().is_some_and(|sound| {
        rules
            .lock()
            .is_ok_and(|rules| sound_id_is_blocked(&rules.ids, &sound.identifier))
    });
    let source_matches = event.sound.as_ref().is_some_and(|sound| {
        source
            .checked_sub(1)
            .and_then(|index| SoundSource::ALL.get(index))
            .is_some_and(|source| sound.source == *source)
    });
    if sound_blocker_matches(source, id_matches, source_matches) {
        *event.sound = None;
    }
}

fn parse_sound_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| Identifier::parse(line.trim()).ok())
        .map(|id| id.to_string())
        .collect()
}

fn serialize_ids(ids: &BTreeSet<String>) -> String {
    ids.iter().map(|id| format!("{id}\n")).collect()
}

fn sound_id_is_blocked(ids: &BTreeSet<String>, id: &str) -> bool {
    ids.contains(id)
}

fn sound_blocker_matches(source: usize, id_matches: bool, source_matches: bool) -> bool {
    if source == config::SOUND_BLOCKER_IDS_ONLY {
        id_matches
    } else {
        id_matches || source == 0 || source_matches
    }
}

pub fn free_look(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    if config::enabled(host, config::FREE_LOOK_ENABLED) && !host.camera_type().is_first_person() {
        event.yaw = config::number(host, config::FREE_LOOK_YAW, f64::from(event.yaw)) as f32;
        event.pitch = config::number(host, config::FREE_LOOK_PITCH, f64::from(event.pitch))
            .clamp(-90.0, 90.0) as f32;
    }
}

pub fn name_protect(host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
    if !config::enabled(host, config::NAME_PROTECT_ENABLED) || event.kind != "minecraft:player" {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(name) = player.entity().name(host) else {
        return;
    };
    if let Some(text) = event.text.as_mut() {
        *text = text.replace(&name, "seasnail");
    }
}

pub fn esp(host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
    if !config::enabled(host, config::ESP_ENABLED) {
        return;
    }
    if config::enabled(host, config::ESP_PLAYERS_ONLY) && event.kind != "minecraft:player" {
        return;
    }
    *event.outline = Some(0x00FF_FFFF);
}

pub fn hand_view(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) {
    if !config::enabled(host, config::HAND_VIEW_ENABLED) {
        return;
    }
    event.render.translation = [
        config::number(host, config::HAND_VIEW_X, 0.0) as f32,
        config::number(host, config::HAND_VIEW_Y, 0.0) as f32,
        config::number(host, config::HAND_VIEW_Z, 0.0) as f32,
    ];
    event.render.rotation = [
        config::number(host, config::HAND_VIEW_PITCH, 0.0) as f32,
        config::number(host, config::HAND_VIEW_YAW, 0.0) as f32,
        config::number(host, config::HAND_VIEW_ROLL, 0.0) as f32,
    ];
    event.render.scale = config::number(host, config::HAND_VIEW_SCALE, 1.0) as f32;
}

pub fn sky(host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
    if config::enabled(host, config::TIME_ENABLED) {
        event.day_time = config::number(host, config::TIME_VALUE, 0.0) as i64;
    }
    if config::enabled(host, config::WEATHER_ENABLED) {
        event.rain = config::number(host, config::WEATHER_RAIN, 0.0) as f32;
        event.thunder = config::number(host, config::WEATHER_THUNDER, 0.0) as f32;
    }
    if config::enabled(host, config::NO_WEATHER_ENABLED)
        || config::enabled(host, config::NO_RAIN_ENABLED)
    {
        event.rain = 0.0;
    }
    if config::enabled(host, config::NO_WEATHER_ENABLED)
        || config::enabled(host, config::NO_THUNDER_ENABLED)
    {
        event.thunder = 0.0;
    }
}

pub fn timer(host: &dyn ClientHost, event: &mut TickTargetMillisEvent) {
    if config::enabled(host, config::TIMER_ENABLED) {
        let multiplier = config::number(host, config::TIMER_MULTIPLIER, 1.0).clamp(0.1, 5.0) as f32;
        event.millis /= multiplier;
    }
}

pub fn click_input(
    host: &dyn ClientHost,
    event: &mut ClientClickInputEvent,
    fast_use_rules: &Mutex<FastUseRules>,
) -> Option<ClickInput> {
    let fast_use = config::enabled(host, config::FAST_USE_ENABLED);
    let break_delay = config::enabled(host, config::BREAK_DELAY_ENABLED);
    if !fast_use && !break_delay {
        return None;
    }
    let mut input = event.vanilla;
    if fast_use {
        let mode = config::choice(host, config::FAST_USE_MODE, 0);
        let (item_selected, block_item) = if mode == 0 {
            (false, false)
        } else {
            let held = Hand::BOTH.map(|hand| host.local_held_stack(hand));
            let selected_items = fast_use_rules.lock().ok();
            let item_selected = held.iter().flatten().any(|stack| {
                selected_items
                    .as_ref()
                    .is_some_and(|rules| rules.item_keys.contains(&stack.item()))
            });
            let block_item = config::enabled(host, config::FAST_USE_BLOCKS)
                && held
                    .iter()
                    .flatten()
                    .any(|stack| host.item_block(stack.item()).is_some());
            (item_selected, block_item)
        };
        let cooldown = if fast_use_applies(mode, item_selected, block_item) {
            config::number(host, config::FAST_USE_COOLDOWN, 0.0).clamp(0.0, 4.0) as i32
        } else {
            4
        };
        input.right_click_delay = cooldown;
        input.use_delay = cooldown as u32;
    }
    if break_delay {
        input.miss_time =
            config::number(host, config::BREAK_DELAY_TICKS, 0.0).clamp(0.0, 5.0) as i32;
    }
    Some(input)
}

fn fast_use_applies(mode: u32, item_selected: bool, block_item: bool) -> bool {
    mode == 0 || item_selected || block_item
}

pub fn anti_afk(host: &mut dyn ClientHost) {
    if !config::enabled(host, config::ANTI_AFK_ENABLED) {
        return;
    }
    let Some([yaw, pitch]) = host.local_rotation() else {
        return;
    };
    let yaw = yaw + config::number(host, config::ANTI_AFK_SPIN_SPEED, 7.0).clamp(0.1, 30.0) as f32;
    let _ = host.set_local_rotation(yaw, pitch);
    let _ = host.set_local_head_yaw(yaw);
    let _ = host.set_local_body_yaw(yaw);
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

#[cfg(test)]
mod tests {
    use super::{
        TriggerBotState, aim_angles, block_shape_geometry, collision_intersects, fast_use_applies,
        freecam_delta, has_support_from, is_player_movement_packet, parse_item_ids,
        parse_sound_ids, serialize_ids, should_spider_climb, sound_blocker_matches,
        sound_id_is_blocked, wrap_degrees,
    };
    use std::collections::BTreeSet;

    #[test]
    fn block_selection_geometry_offsets_and_outlines_one_shape() {
        let (lines, quads) = block_shape_geometry([3, -1, 8], [0.25, 0.0, 0.0, 0.75, 1.0, 1.0]);
        assert_eq!(lines.len(), 12);
        assert_eq!(quads.len(), 6);
        assert_eq!(lines[0].from, [3.25, -1.0, 8.0]);
        assert_eq!(lines[0].to, [3.75, -1.0, 8.0]);
    }

    #[test]
    fn spider_climbs_only_below_its_vertical_velocity_limit() {
        assert!(should_spider_climb(-0.2));
        assert!(should_spider_climb(0.199));
        assert!(!should_spider_climb(0.2));
        assert!(!should_spider_climb(0.3));
    }

    #[test]
    fn aim_angles_follow_minecraft_yaw_and_pitch_conventions() {
        assert_eq!(aim_angles([0.0; 3], [0.0, 0.0, 1.0]), Some([0.0, 0.0]));
        assert_eq!(aim_angles([0.0; 3], [1.0, 0.0, 0.0]), Some([-90.0, 0.0]));
        assert_eq!(aim_angles([0.0; 3], [0.0, 1.0, 0.0]), Some([0.0, -90.0]));
        assert_eq!(wrap_degrees(181.0), -179.0);
        assert_eq!(wrap_degrees(-181.0), 179.0);
    }

    #[test]
    fn freecam_movement_is_normalized_and_uses_look_direction() {
        assert_eq!(freecam_delta(1, 0, 0, 0.0, 0.0, 6.0, 0.5), [0.0, 0.0, 3.0]);
        assert_eq!(freecam_delta(0, 1, 0, 0.0, 0.0, 6.0, 0.5), [3.0, 0.0, 0.0]);
        assert_eq!(freecam_delta(0, 0, 1, 0.0, 0.0, 6.0, 0.5), [0.0, 3.0, 0.0]);
        let diagonal = freecam_delta(1, 1, 0, 0.0, 0.0, 6.0, 0.5);
        assert!((diagonal[0].hypot(diagonal[2]) - 3.0).abs() < 1e-9);
        assert_eq!(freecam_delta(0, 0, 0, 0.0, 0.0, 6.0, 0.5), [0.0; 3]);
    }

    #[test]
    fn freecam_filters_only_player_movement_packets() {
        assert!(is_player_movement_packet("minecraft:move_player_pos"));
        assert!(is_player_movement_packet("minecraft:move_player_rot"));
        assert!(!is_player_movement_packet("minecraft:player_command"));
        assert!(!is_player_movement_packet("minecraft:client_tick_end"));
    }

    #[test]
    fn trigger_bot_starts_armed() {
        assert!(TriggerBotState::default().armed);
    }

    #[test]
    fn parkour_support_uses_the_shrunk_footprint_and_lowered_box() {
        let bounds = [[0.2, 1.0, 0.2], [0.8, 2.8, 0.8]];
        let floor = |pos| {
            if pos == [0, 0, 0] {
                vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
            } else {
                vec![]
            }
        };
        assert!(has_support_from(bounds, 0.001, floor));
        assert!(!has_support_from(bounds, 0.001, |_| vec![]));

        let over_edge = [[0.98, 1.0, 0.2], [1.58, 2.8, 0.8]];
        let edge_floor = |pos| {
            if pos == [0, 0, 0] {
                vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
            } else {
                vec![]
            }
        };
        assert!(has_support_from(over_edge, 0.0, edge_floor));
        assert!(!has_support_from(over_edge, 0.1, edge_floor));
    }

    #[test]
    fn parkour_collision_test_rejects_touching_faces() {
        assert!(!collision_intersects(
            [1.0, 0.5, 0.2],
            [1.5, 1.0, 0.8],
            [0, 0, 0],
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        ));
    }

    #[test]
    fn sound_blocker_ids_are_validated_deduplicated_and_round_trip() {
        let ids = parse_sound_ids(
            "minecraft:ui.button.click\ninvalid sound id\nminecraft:ui.button.click\nother:chime\n",
        );
        assert_eq!(
            ids,
            BTreeSet::from([
                "minecraft:ui.button.click".to_owned(),
                "other:chime".to_owned(),
            ])
        );
        assert!(sound_id_is_blocked(&ids, "minecraft:ui.button.click"));
        assert!(!sound_id_is_blocked(&ids, "minecraft:entity.pig.ambient"));
        assert_eq!(parse_sound_ids(&serialize_ids(&ids)), ids);
    }

    #[test]
    fn fast_use_item_ids_are_validated_deduplicated_and_round_trip() {
        let ids = parse_item_ids(
            "minecraft:apple\ninvalid item id\nminecraft:apple\nother:custom_item\n",
        );
        assert_eq!(
            ids,
            BTreeSet::from(["minecraft:apple".to_owned(), "other:custom_item".to_owned(),])
        );
        assert_eq!(parse_item_ids(&serialize_ids(&ids)), ids);
    }

    #[test]
    fn fast_use_some_mode_only_matches_selected_items_and_enabled_blocks() {
        assert!(fast_use_applies(0, false, false));
        assert!(fast_use_applies(1, true, false));
        assert!(fast_use_applies(1, false, true));
        assert!(!fast_use_applies(1, false, false));
    }

    #[test]
    fn sound_blocker_supports_source_filters_and_ids_only_mode() {
        assert!(sound_blocker_matches(0, false, false));
        assert!(sound_blocker_matches(1, false, true));
        assert!(sound_blocker_matches(1, true, false));
        assert!(!sound_blocker_matches(
            crate::config::SOUND_BLOCKER_IDS_ONLY,
            false,
            true
        ));
        assert!(sound_blocker_matches(
            crate::config::SOUND_BLOCKER_IDS_ONLY,
            true,
            false
        ));
    }
}
