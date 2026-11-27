use crate::grid::GridTransform;
use crate::{Assets, Dir};
use raylib::color::Color;
use raylib::drawing::RaylibDraw;
use raylib::ffi::Vector2;
use raylib::prelude::Rectangle;

pub struct PlayerState {
    pub position_x: usize,
    pub position_y: usize,
    visual_position: Vector2,
    dir: Dir,
}

impl PlayerState {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            position_x: x,
            position_y: y,
            visual_position: Vector2::new(x as f32, y as f32),
            dir: Dir::Down,
        }
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, t: &GridTransform, assets: &Assets) {
        let p = t.to_screen(self.visual_position);
        let target = Rectangle::new(p.x, p.y, t.cell_size.x, t.cell_size.y);
        assets.player.draw(d, self.sprite_index(), target, Color::WHITE);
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

    pub fn r#move(&mut self, dir: Dir) {
        match dir {
            Dir::Left => self.position_x -= 1,
            Dir::Right => self.position_x += 1,
            Dir::Up => self.position_y -= 1,
            Dir::Down => self.position_y += 1,
        }
        self.dir = dir;
    }

    pub fn is_moving(&self) -> bool {
        let target = Vector2::new(self.position_x as f32, self.position_y as f32);
        self.visual_position != target
    }

    fn sprite_index(&self) -> u32 {
        match self.dir {
            Dir::Up => 1,
            Dir::Down => 0,
            Dir::Left => 3,
            Dir::Right => 2,
        }
    }
}