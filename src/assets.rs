use crate::Dir;
use crate::sprite_sheet::SpriteSheet;
use crate::tile::{BarrierState, TileColor};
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
        (&self.elements, 15 * 16 + Self::base(color))
    }

    pub fn spikes(&self, color: &TileColor) -> (&SpriteSheet, u32) {
        (&self.elements, Self::base(color) + 14 * 16)
    }

    pub fn exit(&self, dir: &Dir) -> (&SpriteSheet, u32) {
        let idx = match dir {
            Dir::Up => 233,
            Dir::Down => 232,
            Dir::Left => 248,
            Dir::Right => 249,
        };
        (&self.elements, idx)
    }
    pub fn wall(&self) -> (&SpriteSheet, u32) { (&self.elements, 234) }

    pub fn barrier(&self, color: &TileColor, state: &BarrierState) -> (&SpriteSheet, u32) {
        let x = match state {
            BarrierState::Blocking => 0,
            BarrierState::Open => 16,
        };
        (&self.elements, Self::base(color) + 11 * 16 + x)
    }
    pub fn r#box(&self) -> (&SpriteSheet, u32) {
        (&self.elements, 13 * 16 + 13)
    }

    fn base(color: &TileColor) -> u32 {
        match color {
            TileColor::Yellow => 12,
            TileColor::Green => 13,
            TileColor::Red => 14,
            TileColor::Blue => 15,
        }
    }
}