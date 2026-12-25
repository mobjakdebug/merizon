//! Client terrain visibility filter. Collision and server state are unchanged.
use mod_api::{BlockPart, BlockRenderVisibilityEvent, ClientHost};

pub const ENABLED: &str = "render.xray";
pub struct Xray;

const ORES: &[&str] = &[
    "minecraft:coal_ore",
    "minecraft:deepslate_coal_ore",
    "minecraft:iron_ore",
    "minecraft:deepslate_iron_ore",
    "minecraft:gold_ore",
    "minecraft:deepslate_gold_ore",
    "minecraft:lapis_ore",
    "minecraft:deepslate_lapis_ore",
    "minecraft:redstone_ore",
    "minecraft:deepslate_redstone_ore",
    "minecraft:diamond_ore",
    "minecraft:deepslate_diamond_ore",
    "minecraft:emerald_ore",
    "minecraft:deepslate_emerald_ore",
    "minecraft:copper_ore",
    "minecraft:deepslate_copper_ore",
    "minecraft:nether_gold_ore",
    "minecraft:nether_quartz_ore",
    "minecraft:ancient_debris",
];

#[mod_api::horizon_part]
impl BlockPart for Xray {
    fn block_render_visibility(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        if crate::config::enabled(host, ENABLED) {
            event.hidden |= !ORES
                .iter()
                .any(|id| host.block_key(id) == Some(event.state.block()));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn filters_terrain_and_keeps_vanilla_ores() {
        assert_eq!(super::ORES.len(), 19);
        assert!(super::ORES.contains(&"minecraft:deepslate_diamond_ore"));
        assert!(!super::ORES.contains(&"minecraft:stone"));
    }
}
