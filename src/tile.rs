
pub enum Tile { None, Floor, Wall, Exit, Button, Spike }

const TILE_WALL: &str = "wall";
const TILE_EXIT: &str = "exit";
// Keep sorted
const TILE_KEYS: [&str; 2] = [TILE_EXIT, TILE_WALL];
impl Tile {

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