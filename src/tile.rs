use crate::Dir;
use crate::assets::Assets;
use crate::entity::EntityKind;
use crate::level::EntityModel;
use raylib::prelude::*;

pub enum Tile { None, Wall, Exit(Dir), Button(TileColor), Spike(TileColor), Barrier(TileColor, BarrierState) }
pub enum TileColor { Yellow, Green, Red, Blue }
pub enum BarrierState { Blocking, Open }

const TILE_WALL: &str = "wall";
const TILE_EXIT: &str = "exit";
const TILE_BUTTON: &str = "button";
const TILE_BARRIER: &str = "barrier";
const TILE_SPIKE: &str = "spikes";
// Keep sorted
pub const TILE_KEYS: [&str; 5] = [TILE_BARRIER, TILE_BUTTON, TILE_EXIT, TILE_WALL, TILE_SPIKE];

const COLOR_YELLOW: &str = "yellow";
const COLOR_GREEN: &str = "green";
const COLOR_RED: &str = "red";
const COLOR_BLUE: &str = "blue";
impl Tile {
    pub fn blocks_for(&self, entity: &EntityKind) -> bool {
        match (self, entity) {
            (Tile::None, _) => false,
            (Tile::Wall, _) => true,
            (Tile::Barrier(_, BarrierState::Blocking), _) => true,
            (Tile::Barrier(_, BarrierState::Open), _) => false,
            (Tile::Exit(_), EntityKind::Player(_)) => false,
            (Tile::Exit(_), EntityKind::Box) => true,
            (Tile::Button(_), _) => false,
            (Tile::Spike(_), _) => false,
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, dest: Rectangle, assets: &Assets) {
        let Some((sprite_sheet, idx)) = (match self {
            Tile::None => None,
            Tile::Wall => Some(assets.wall()),
            Tile::Barrier(color, state) => Some(assets.barrier(color, state)),
            Tile::Exit(dir) => Some(assets.exit(dir)),
            Tile::Button(color) => Some(assets.button(color)),
            Tile::Spike(color) => Some(assets.spikes(color)),
        }) else { return; };
        sprite_sheet.draw(d, idx, dest, Color::WHITE)
    }
}

impl From<&EntityModel> for Tile {
    fn from(value: &EntityModel) -> Self {
        match value.r#type.as_ref() {
            TILE_WALL => Tile::Wall,
            TILE_BARRIER => Tile::Barrier(value.color.as_deref().unwrap_or("").into(), BarrierState::Blocking),
            TILE_EXIT => Tile::Exit(value.orientation().expect("exit must have an orientation")),
            TILE_BUTTON => Tile::Button(value.color.as_deref().unwrap_or("").into()),
            TILE_SPIKE => Tile::Spike(value.color.as_deref().unwrap_or("").into()),
            _ => Tile::None,
        }
    }
}

impl From<&str> for TileColor {
    fn from(value: &str) -> Self {
        match value {
            COLOR_BLUE => TileColor::Blue,
            COLOR_YELLOW => TileColor::Yellow,
            COLOR_GREEN => TileColor::Green,
            _ => TileColor::Red,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::tile::TILE_KEYS;

    #[test]
    fn test_entity_keys_is_sorted() {
        assert!(TILE_KEYS.iter().is_sorted())
    }
}