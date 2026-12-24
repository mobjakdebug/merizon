//! Horizon-native minimap configuration.

use mod_api::{ClientHost, Corner, Minimap};

use crate::config;

pub fn corner_from_index(index: u32) -> Corner {
    match index {
        0 => Corner::TopLeft,
        1 => Corner::TopRight,
        2 => Corner::BottomLeft,
        _ => Corner::BottomRight,
    }
}

pub fn active_minimap(host: &dyn ClientHost) -> Option<Minimap> {
    if !config::minimap_enabled(host) {
        return None;
    }

    Some(Minimap {
        corner: corner_from_index(config::minimap_corner(host)),
        size: config::minimap_size(host) as f32,
        blocks_per_pixel: config::minimap_blocks_per_pixel(host) as f32,
        rotate: config::minimap_rotate(host),
        round: config::minimap_round(host),
    })
}

#[cfg(test)]
mod tests {
    use super::corner_from_index;
    use mod_api::Corner;

    #[test]
    fn corners_follow_the_settings_order() {
        assert_eq!(corner_from_index(0), Corner::TopLeft);
        assert_eq!(corner_from_index(1), Corner::TopRight);
        assert_eq!(corner_from_index(2), Corner::BottomLeft);
        assert_eq!(corner_from_index(3), Corner::BottomRight);
        assert_eq!(corner_from_index(u32::MAX), Corner::BottomRight);
    }
}
