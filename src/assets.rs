//! Asset access that works both from disk (default, for development)
//! and from the binary itself (`--features embed-assets`, for release).
//!
//! Paths are relative to the `assets/` directory, e.g. `"levels/1.json"`.

use crate::Dir;
use crate::sprite_sheet::SpriteSheet;
use crate::tile::{TileColor, TileState};
use anyhow::Context;
use raylib::{RaylibHandle, RaylibThread};
use std::borrow::Cow;

pub struct Assets {
    floor: SpriteSheet,
    player: SpriteSheet,
    elements: SpriteSheet,
}

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> anyhow::Result<Self> {
        Ok(
            Assets {
                floor: SpriteSheet::load(rl, &thread, &read("sprites/metal_ground.png")?, 16, 16)?,
                player: SpriteSheet::load(rl, &thread, &read("sprites/player.png")?, 32, 32)?,
                elements: SpriteSheet::load(rl, &thread, &read("sprites/elements.png")?, 16, 16)?,
            }
        )
    }

    pub fn player(&self, dir: &Dir, dead: bool) -> (&SpriteSheet, u32) {
        let idx = match (dir, dead) {
            (Dir::Up, false) => 1,
            (Dir::Down, false) => 0,
            (Dir::Left, false) => 4,
            (Dir::Right, false) => 3,
            (Dir::Right, true) | (Dir::Down, true) => 2,
            (Dir::Left, true) | (Dir::Up, true) => 5,
        };
        (&self.player, idx)
    }

    pub fn floor(&self, idx: u32) -> (&SpriteSheet, u32) { (&self.floor, idx % 4) }

    pub fn button(&self, color: &TileColor) -> (&SpriteSheet, u32) {
        (&self.elements, Self::base(color) + 15 * 16)
    }

    pub fn spikes(&self, color: &TileColor) -> (&SpriteSheet, u32) {
        (&self.elements, Self::base(color) + 14 * 16)
    }
    pub fn spike_overlay(&self) -> (&SpriteSheet, u32) {
        (&self.elements, 13 * 16 + 12)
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

    pub fn barrier(&self, color: &TileColor, state: &TileState) -> (&SpriteSheet, u32) {
        let x = match state {
            TileState::Active => 0,
            TileState::Inactive => 16,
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


#[cfg(feature = "embed-assets")]
static ASSETS: include_dir::Dir = include_dir::include_dir!("$CARGO_MANIFEST_DIR/assets");

/// Reads the raw bytes of an asset.
#[cfg(feature = "embed-assets")]
pub fn read(path: &str) -> anyhow::Result<Cow<'static, [u8]>> {
    let file = ASSETS
        .get_file(path)
        .with_context(|| format!("asset not found: {path}"))?;
    Ok(Cow::Borrowed(file.contents()))
}

/// Reads the raw bytes of an asset.
#[cfg(not(feature = "embed-assets"))]
pub fn read(path: &str) -> anyhow::Result<Cow<'static, [u8]>> {
    let full = format!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/{}"), path);
    let bytes = std::fs::read(&full).with_context(|| format!("failed to read asset: {full}"))?;
    Ok(Cow::Owned(bytes))
}

/// Reads an asset as UTF-8 text.
pub fn read_str(path: &str) -> anyhow::Result<Cow<'static, str>> {
    Ok(match read(path)? {
        Cow::Borrowed(bytes) => Cow::Borrowed(
            std::str::from_utf8(bytes).with_context(|| format!("asset is not UTF-8: {path}"))?,
        ),
        Cow::Owned(bytes) => Cow::Owned(
            String::from_utf8(bytes).with_context(|| format!("asset is not UTF-8: {path}"))?,
        ),
    })
}

#[cfg(test)]
mod test {
    #[test]
    fn test_missing_asset_errors() {
        assert!(super::read("levels/does_not_exist.json").is_err());
    }

    #[test]
    fn test_reads_existing_asset() {
        assert!(!super::read("sprites/player.png").unwrap().is_empty());
        assert!(super::read_str("levels/1.json").unwrap().contains("\"level\""));
    }
}
