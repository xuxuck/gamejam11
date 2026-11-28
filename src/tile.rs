use crate::Dir;
use crate::assets::Assets;
use crate::entity::EntityKind;
use crate::level::EntityModel;
use raylib::prelude::*;

pub enum Tile { None, Wall(Option<TileColor>), Exit(Dir), Button(TileColor), Spike(TileColor) }
pub enum TileColor { Yellow, Green, Red, Blue }

const TILE_WALL: &str = "wall";
const TILE_EXIT: &str = "exit";
const TILE_BUTTON: &str = "button";
const TILE_SPIKE: &str = "spikes";
// Keep sorted
pub const TILE_KEYS: [&str; 4] = [TILE_BUTTON, TILE_EXIT, TILE_WALL, TILE_SPIKE];

const COLOR_YELLOW: &str = "yellow";
const COLOR_GREEN: &str = "green";
const COLOR_RED: &str = "red";
const COLOR_BLUE: &str = "blue";
impl Tile {
    pub fn blocks_for(&self, entity: &EntityKind) -> bool {
        match (self, entity) {
            (Tile::None, _) => false,
            (Tile::Wall(_), _) => true,
            (Tile::Exit(_), EntityKind::Player(_)) => false,
            (Tile::Exit(_), EntityKind::Box) => true,
            (Tile::Button(_), _) => false,
            (Tile::Spike(_), _) => false,
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, dest: Rectangle, assets: &Assets) {
        let Some((sprite_sheet, idx)) = (match self {
            Tile::None => None,
            Tile::Wall(color) => Some(assets.wall(color)),
            Tile::Exit(dir) => Some(assets.exit(dir)),
            Tile::Button(color) => Some(assets.button(color)),
            Tile::Spike(_) => None,
        }) else { return; };
        sprite_sheet.draw(d, idx, dest, Color::WHITE)
    }
}

impl From<&EntityModel> for Tile {
    fn from(value: &EntityModel) -> Self {
        match value.r#type.as_ref() {
            TILE_WALL => Tile::Wall(value.color.as_deref().map(TileColor::from)),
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