use raylib::prelude::*;
use crate::{Action, Dir};
use crate::entity::EntityState;
use crate::grid::GridTransform;

pub struct LevelState {
    pos: Vector2,
    cells_x: usize,
    cells_y: usize,
    cell_size: Vector2,
    player: EntityState
}

impl LevelState {
    pub fn new(pos: Vector2, cells_x: usize, cells_y: usize, player_x: usize, player_y: usize) -> Self {
        Self {
            pos,
            cells_x,
            cells_y,
            cell_size: Vector2::new(40.0, 40.0),
            player: EntityState::new(player_x, player_y),
        }
    }
    pub fn draw(&self, d: &mut impl RaylibDraw) {
        self.draw_grid(d);
        self.player.draw(d, &self.transform());
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        if !self.player.is_moving() {
            for action in actions {
                match action {
                    Action::Move(Dir::Left) => self.player.position_x -= 1,
                    Action::Move(Dir::Right) => self.player.position_x += 1,
                    Action::Move(Dir::Up) => self.player.position_y -= 1,
                    Action::Move(Dir::Down) => self.player.position_y += 1,
                }
            }
        }
        self.player.update(dt);
    }
    fn draw_grid(&self, d: &mut impl RaylibDraw) {
        draw_grid(d, self.pos, self.cell_size, self.cells_x, self.cells_y);
    }

    fn transform(&self) -> GridTransform {
        GridTransform { origin: self.pos, cell_size: self.cell_size }
    }
}


fn draw_grid(d: &mut impl RaylibDraw, pos: Vector2, cell_size: Vector2, cells_x: usize, cells_y: usize) {
    let cell_x = cell_size.multiply(Vector2::new(1.0, 0.0));
    let cell_y = cell_size.multiply(Vector2::new(0.0, 1.0));
    [
        (cells_x, cell_x, cell_y.scale(cells_y as f32)),
        (cells_y, cell_y, cell_x.scale(cells_x as f32))
    ].into_iter().for_each(|(cells, step, line)| {
        for x in 0..=cells {
            let start_pos = pos + step.scale(x as f32);
            let end_pos = start_pos + line;
            d.draw_line_ex(start_pos, end_pos, 1.0, Color::WHITE);
        }
    });
}