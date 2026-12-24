//! Client-side fog clearing. Pushes fog starts and ends past the configured distance.

use mod_api::{ClientHost, FogData, RenderFogEvent};

use crate::config;

pub fn apply(host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
    if !config::fog_enabled(host) {
        return;
    }
    apply_to_fog(event.fog, config::fog_distance(host) as f32);
}

pub fn apply_to_fog(fog: &mut FogData, start: f32) {
    if !start.is_finite() || start <= 0.0 {
        return;
    }
    let end = start * 1.25;
    fog.environmental_start = start;
    fog.environmental_end = end;
    fog.render_distance_start = start;
    fog.render_distance_end = end;
    fog.sky_end = end;
    fog.cloud_end = end;
}

#[cfg(test)]
mod tests {
    use super::apply_to_fog;
    use mod_api::FogData;

    fn fog() -> FogData {
        FogData {
            color: [0.4, 0.5, 0.8, 1.0],
            environmental_start: 0.0,
            environmental_end: 192.0,
            render_distance_start: 0.0,
            render_distance_end: 256.0,
            sky_end: 256.0,
            cloud_end: 256.0,
        }
    }

    #[test]
    fn clearing_keeps_the_color_and_moves_fog_ends() {
        let mut data = fog();
        apply_to_fog(&mut data, 1024.0);
        assert_eq!(data.color, [0.4, 0.5, 0.8, 1.0]);
        assert_eq!(data.environmental_start, 1024.0);
        assert_eq!(data.environmental_end, 1280.0);
        assert_eq!(data.render_distance_start, 1024.0);
        assert_eq!(data.render_distance_end, 1280.0);
        assert_eq!(data.sky_end, 1280.0);
        assert_eq!(data.cloud_end, 1280.0);
    }

    #[test]
    fn invalid_distances_leave_the_fog_alone() {
        let original = fog();
        for bad in [f32::NAN, f32::INFINITY, 0.0, -12.0] {
            let mut data = original;
            apply_to_fog(&mut data, bad);
            assert_eq!(data, original);
        }
    }
}
