use crate::Dir;
use crate::sprite_sheet::SpriteSheet;
use crate::tile::TileColor;
use raylib::{RaylibHandle, RaylibThread};

pub struct Assets {
    floor: SpriteSheet,
    player: SpriteSheet,
    elements: SpriteSheet,
}

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> anyhow::Result<Self> {
        Ok(
            Assets {
                floor: SpriteSheet::load(rl, &thread, "assets/sprites/metal_ground.png", 16, 16)?,
                player: SpriteSheet::load(rl, &thread, "assets/sprites/player.png", 32, 32)?,
                elements: SpriteSheet::load(rl, &thread, "assets/sprites/elements.png", 16, 16)?,
            }
        )
    }

    pub fn player(&self, dir: &Dir) -> (&SpriteSheet, u32) {
        let idx = match dir {
            Dir::Up => 1,
            Dir::Down => 0,
            Dir::Left => 3,
            Dir::Right => 2,
        };
        (&self.player, idx)
    }

    pub fn floor(&self, idx: u32) -> (&SpriteSheet, u32) { (&self.floor, idx % 4) }

    pub fn button(&self, color: &TileColor) -> (&SpriteSheet, u32) {
        let idx = match color {
            TileColor::Yellow => 252,
            TileColor::Green => 253,
            TileColor::Red => 254,
            TileColor::Blue => 255,
        };
        (&self.elements, idx)
    }

    pub fn spikes(&self, color: &TileColor) -> (&SpriteSheet, u32) {
        let idx = match color {
            TileColor::Yellow => 236,
            TileColor::Green => 237,
            TileColor::Red => 238,
            TileColor::Blue => 239,
        };
        (&self.elements, idx)
    }
}