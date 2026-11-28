pub(crate) mod player;

use crate::Dir;
use crate::assets::Assets;
use crate::entity::EntityKind::Player;
use crate::grid::GridTransform;
use crate::level::EntityModel;
use crate::sprite_sheet::SpriteSheet;
use player::PlayerState;
use raylib::prelude::*;

const ENTITY_PLAYER: &str = "player";
const ENTITY_BOX: &str = "box";
// keep sorted
pub const ENTITY_KEYS: [&str; 2] = [ENTITY_BOX, ENTITY_PLAYER];

pub enum EntityKind {
    Player(PlayerState),
    Box,
}
impl EntityKind {
    pub fn new(key: &EntityModel) -> Option<EntityKind> {
        match key.r#type.as_str() {
            ENTITY_PLAYER => Some(Player(PlayerState::new(key.orientation()))),
            ENTITY_BOX => Some(EntityKind::Box),
            _ => None
        }
    }
}

pub struct Entity {
    pub kind: EntityKind,
    x: usize,
    y: usize,
    visual_position: Vector2,
}
impl Entity {
    pub fn new(x: usize, y: usize, model: &EntityModel) -> Option<Self> {
        EntityKind::new(model).map(|kind| Self { kind, x, y, visual_position: Vector2::new(x as f32, y as f32) })
    }
    /// Updates the position and potentially the direction
    pub fn r#move(&mut self, dir: Dir) {
        match dir {
            Dir::Left => self.x -= 1,
            Dir::Right => self.x += 1,
            Dir::Up => self.y -= 1,
            Dir::Down => self.y += 1,
        }
        if let Player(state) = &mut self.kind { state.r#move(dir) }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, t: &GridTransform, assets: &Assets) {
        let p = t.to_screen(self.visual_position);
        let target = Rectangle::new(p.x, p.y, t.cell_size.x, t.cell_size.y);
        let (sprite_sheet, idx) = self.sprite(assets);
        sprite_sheet.draw(d, idx, target, Color::WHITE);
    }
    pub fn update(&mut self, dt: f32) {
        const SPEED: f32 = 6.0; // cells per second

        let target = Vector2::new(self.x as f32, self.y as f32);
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
        let target = Vector2::new(self.x as f32, self.y as f32);
        self.visual_position != target
    }

    pub fn is_pushable_by(&self, kind: &EntityKind) -> bool {
        match (&self.kind, kind) {
            (EntityKind::Player(_), _) => false,
            (EntityKind::Box, EntityKind::Box) => false,
            (EntityKind::Box, EntityKind::Player(_)) => true,
        }
    }

    fn sprite<'a>(&'a self, assets: &'a Assets) -> (&'a SpriteSheet, u32) {
        match &self.kind {
            Player(state) => assets.player(state.dir()),
            EntityKind::Box => assets.r#box(),
        }
    }

    pub fn position(&self) -> (usize, usize) { (self.x, self.y) }
}

#[cfg(test)]
mod test {
    use crate::entity::ENTITY_KEYS;

    #[test]
    fn test_entity_keys_is_sorted() {
        assert!(ENTITY_KEYS.iter().is_sorted())
    }
}