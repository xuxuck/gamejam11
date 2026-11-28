use crate::entity::EntityKind;

pub enum Tile { None, Wall, Exit, Button, Spike }

const TILE_WALL: &str = "wall";
const TILE_EXIT: &str = "exit";
// Keep sorted
pub const TILE_KEYS: [&str; 2] = [TILE_EXIT, TILE_WALL];
impl Tile {
    pub fn blocks_for(&self, entity: &EntityKind) -> bool {
        match (self, entity) {
            (Tile::None, _) => false,
            (Tile::Wall, _) => true,
            (Tile::Exit, EntityKind::Player(_)) => false,
            (Tile::Exit, EntityKind::Box) => true,
            (Tile::Button, _) => false,
            (Tile::Spike, _) => false,
        }
    }
}

impl From<&str> for Tile {

    fn from(value: &str) -> Self {
        match value {
            TILE_WALL => Tile::Wall,
            TILE_EXIT => Tile::Exit,
            _ => Tile::None,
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