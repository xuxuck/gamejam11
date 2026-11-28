use crate::Dir;
use crate::assets::Assets;
use crate::entity::EntityKind;
use crate::level::EntityModel;
use raylib::prelude::*;

pub enum Tile { None, Wall, Exit(Dir), Button(TileColor), Spike(TileColor, TileState), Barrier(TileColor, TileState) }
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub enum TileColor { Yellow, Green, Red, Blue }
pub enum TileState { Active, Inactive }

const TILE_WALL: &str = "wall";
const TILE_EXIT: &str = "exit";
const TILE_BUTTON: &str = "button";
const TILE_BARRIER: &str = "barrier";
const TILE_SPIKE: &str = "spikes";
// Keep sorted
pub const TILE_KEYS: [&str; 5] = [TILE_BARRIER, TILE_BUTTON, TILE_EXIT, TILE_SPIKE, TILE_WALL];

const COLOR_YELLOW: &str = "yellow";
const COLOR_GREEN: &str = "green";
const COLOR_RED: &str = "red";
const COLOR_BLUE: &str = "blue";
pub const TILE_COLORS: [&str; 4] = [COLOR_YELLOW, COLOR_GREEN, COLOR_RED, COLOR_BLUE];

/// Whether a tile of this type needs a valid `color` field
pub fn requires_color(tile_type: &str) -> bool {
    matches!(tile_type, TILE_BARRIER | TILE_SPIKE)
}

impl Tile {
    pub fn blocks_for(&self, entity: &EntityKind) -> bool {
        match (self, entity) {
            (Tile::None, _) => false,
            (Tile::Wall, _) => true,
            (Tile::Barrier(_, TileState::Active), _) => true,
            (Tile::Barrier(_, TileState::Inactive), _) => false,
            (Tile::Exit(_), EntityKind::Player(_)) => false,
            (Tile::Exit(_), EntityKind::Box) => true,
            (Tile::Button(_), _) => false,
            (Tile::Spike(_, _), _) => false,
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, dest: Rectangle, assets: &Assets) {
        let Some((sprite_sheet, idx)) = (match self {
            Tile::None => None,
            Tile::Wall => Some(assets.wall()),
            Tile::Barrier(color, state) => Some(assets.barrier(color, state)),
            Tile::Exit(dir) => Some(assets.exit(dir)),
            Tile::Button(color) => Some(assets.button(color)),
            Tile::Spike(color, state) => {
                match state {
                    TileState::Active => {
                        let (sprite_sheet, idx) = assets.spikes(color);
                        sprite_sheet.draw(d, idx, dest, Color::WHITE);
                        Some(assets.spike_overlay())
                    },
                    TileState::Inactive => Some(assets.spikes(color)),
                }
            },
        }) else { return; };
        sprite_sheet.draw(d, idx, dest, Color::WHITE)
    }
}

impl From<&EntityModel> for Tile {
    fn from(value: &EntityModel) -> Self {
        match value.r#type.as_ref() {
            TILE_WALL => Tile::Wall,
            TILE_BARRIER => Tile::Barrier(value.color.as_deref().unwrap_or("").into(), value.state().unwrap()),
            TILE_EXIT => Tile::Exit(value.orientation().expect("exit must have an orientation")),
            TILE_BUTTON => Tile::Button(value.color.as_deref().unwrap_or("").into()),
            TILE_SPIKE => Tile::Spike(value.color.as_deref().unwrap_or("").into(), value.state().unwrap()),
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