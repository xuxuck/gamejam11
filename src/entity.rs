use raylib::prelude::*;
use crate::grid::GridTransform;
use crate::level::LevelModel;

const ENTITY_PLAYER: &str = "player";
const ENTITY_BOX: &str = "box";
// keep sorted
pub const ENTITY_KEYS: [&str; 2] = [ENTITY_BOX, ENTITY_PLAYER];
pub struct PlayerState {
    pub position_x: usize,
    pub position_y: usize,
    visual_position: Vector2,
}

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

impl PlayerState {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            position_x: x,
            position_y: y,
            visual_position: Vector2::new(x as f32, y as f32),
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, t:  &GridTransform) {
        d.draw_circle_v(t.to_screen(self.visual_position) + t.cell_size * 0.5, 15.0, Color::WHITE);
    }
    pub fn update(&mut self, dt: f32) {
        const SPEED: f32 = 4.0; // cells per second

        let target = Vector2::new(self.position_x as f32, self.position_y as f32);
        let offset = target - self.visual_position;
        let dist = offset.length();
        let step = SPEED * dt;

        if dist <= step {
            self.visual_position = target;
        } else {
            self.visual_position += offset.scale(step / dist);
        }
    }

    pub fn is_moving(&self) -> bool {
        let target = Vector2::new(self.position_x as f32, self.position_y as f32);
        self.visual_position != target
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