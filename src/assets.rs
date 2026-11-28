use crate::Dir;
use crate::sprite_sheet::SpriteSheet;
use raylib::{RaylibHandle, RaylibThread};

pub struct Assets {
    floor: SpriteSheet,
    player: SpriteSheet,
}

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> anyhow::Result<Self> {
        Ok(
            Assets {
                floor: SpriteSheet::load(rl, &thread, "assets/sprites/metal_ground.png", 16, 16)?,
                player: SpriteSheet::load(rl, &thread, "assets/sprites/player.png", 32, 32)?,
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
}