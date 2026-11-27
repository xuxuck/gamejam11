pub(crate) mod player;

use player::PlayerState;

const ENTITY_PLAYER: &str = "player";
const ENTITY_BOX: &str = "box";
// keep sorted
pub const ENTITY_KEYS: [&str; 2] = [ENTITY_BOX, ENTITY_PLAYER];

pub enum EntityKind {
    Player(PlayerState),
    Box,
}

impl EntityKind {
    pub fn new(position_x: usize, position_y: usize, key: impl AsRef<str>) -> Option<EntityKind> {
        match key.as_ref() {
            ENTITY_PLAYER => Some(EntityKind::Player(PlayerState::new(position_x, position_y))),
            _ => None
        }
    }
}

#[cfg(test)]
mod test {
    use crate::entity::ENTITY_KEYS;

    #[test]
    fn test_entity_keys_is_sorted() {
        assert!(ENTITY_KEYS.iter().is_sorted())
    }
}