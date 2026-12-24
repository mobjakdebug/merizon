//! Hold-to-zoom and toggle-to-zoom on Horizon's native zoom hook.

use mod_api::{ClientHost, Zoom};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::config;

#[derive(Default)]
pub struct ZoomState {
    active: AtomicBool,
}

impl ZoomState {
    pub fn active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    pub fn set(&self, active: bool) {
        self.active.store(active, Ordering::Relaxed);
    }

    pub fn toggle(&self) -> bool {
        let active = !self.active();
        self.set(active);
        active
    }
}

pub fn active_zoom(state: &ZoomState, host: &dyn ClientHost) -> Option<Zoom> {
    if !config::zoom_enabled(host) {
        return None;
    }

    let active = if config::zoom_toggle_mode(host) {
        state.active()
    } else {
        host.is_down(config::MOD_ID, config::KEY_ZOOM)
    };
    if !active {
        return None;
    }

    let factor = config::zoom_factor(host);
    if factor <= 1.0 {
        return None;
    }

    Some(Zoom {
        factor: factor as f32,
        smooth: config::zoom_smooth(host),
        turn: config::zoom_turn(host) as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::ZoomState;

    #[test]
    fn toggle_flips_the_stored_state() {
        let state = ZoomState::default();
        assert!(!state.active());
        assert!(state.toggle());
        assert!(state.active());
        assert!(!state.toggle());
        assert!(!state.active());
    }
}
