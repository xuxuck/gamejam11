use crate::Action;
use crate::assets::Assets;
use crate::grid::GridTransform;
use crate::level::{LevelModel, LevelState, LevelStatus, Toggles};
use raylib::prelude::*;

pub struct StageManager {
    stage: usize,
    levels: Vec<LevelSlot>,
    width: usize,
    height: usize,
}

impl StageManager {
    pub fn new(width: usize, height: usize) -> Self {
        let stage = 0;
        let mut result = Self { stage, levels: Vec::new(), width, height };
        result.levels = result.levels(stage);
        result
    }
    fn levels(&self, stage: usize) -> Vec<LevelSlot> {
        let levels = levels_per_stage(stage);
        let count = levels.len();
        let split = split(count);
        let w = self.width as f32 / split.1 as f32;
        let h = self.height as f32 / split.0 as f32;
        let models: Vec<_> = levels.iter().map(|(_, new_id)| {
            LevelModel::load(*new_id).unwrap()
        }).collect();
        let max_cells_x = models.iter().map(|m| m.width()).max().unwrap_or(0);
        let max_cells_y = models.iter().map(|m| m.height()).max().unwrap_or(0);
        let cell_size = f32::min(w / max_cells_x as f32, h / max_cells_y as f32);
        levels.iter().zip(models).enumerate().map(|(idx, ((old_id, level), model))| {
            let x = idx % split.1;
            let y = idx / split.1;
            let t = GridTransform { origin: Vector2::new(w * x as f32, h * y as f32), cell_size: Vector2::new(cell_size, cell_size) };
            let toggles = self.levels.iter().find_map(|l| {
                if l.id == *old_id {
                    Some(l.state.toggles().to_owned())
                } else if l.id == *level {
                    Some(l.parent_toggles)
                } else { None }
            }).unwrap_or_default();
            LevelSlot::new(*level, LevelState::new(model, toggles), t, toggles)
        }).collect()
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        self.levels.iter().for_each(|l| l.draw(d, assets));
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        for action in actions {
            if matches!(action, Action::Reset) {
                self.levels = self.levels(self.stage);
                return;
            }
        }
        let busy = self.levels.iter().any(|l| l.busy());
        if busy {
            self.levels.iter_mut().for_each(|l| l.update(dt, &[]));
        } else {
            self.levels.iter_mut().for_each(|l| l.update(dt, actions));
        }

        let still_playing = self.levels.iter().any(|ls| matches!(ls.state.status(), LevelStatus::Playing));
        let at_least_one_win = self.levels.iter().any(|ls| matches!(ls.state.status(), LevelStatus::Win));
        if !still_playing && at_least_one_win {
            self.stage += 1;
            let next_levels = self.levels(self.stage);
            if !next_levels.is_empty() {
                self.levels = next_levels;
            } else { self.stage -= 1; }
        }
    }
    pub fn width(&self) -> usize {
        self.width
    }
}
fn split(levels: usize) -> (usize, usize) {
    let x = levels.trailing_zeros();
    let small = 1usize << (x / 2);        // 2^floor(x/2)
    let large = 1usize << ((x + 1) / 2);  // 2^ceil(x/2)
    (small, large)
}
struct LevelSlot {
    id: usize,
    state: LevelState,
    transform: GridTransform,
    parent_toggles: Toggles,
}

impl LevelSlot {
    pub fn new(id: usize, state: LevelState, transform: GridTransform, toggles: Toggles) -> Self {
        println!("INFO: LEVEL: Starting level {id} with initial toggles {toggles:?}", );
        Self {
            id,
            state, // TODO
            transform,
            parent_toggles: toggles,
        }
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        self.state.draw(d, &self.transform, assets);
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        self.state.update(dt, actions);
    }

    pub fn busy(&self) -> bool { self.state.busy() }
}

fn levels_per_stage(stage: usize) -> &'static [(usize, usize)] {
    match stage {
        0 => &[(0, 1)],
        1 => &[(1, 2)],
        2 => &[(2, 3)],
        3 => &[(3, 4)],
        4 => &[(4, 5)],
        _ => &[]
    }
}