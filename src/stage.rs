use crate::Action;
use crate::assets::Assets;
use crate::grid::GridTransform;
use crate::level::{LevelModel, LevelState, LevelStatus};
use raylib::prelude::*;

pub struct StageManager {
    stage: usize,
    levels: Vec<LevelSlot>,
}

impl StageManager {
    pub fn new() -> Self {
        let stage = 0;
        Self { stage, levels: Self::levels(stage) }
    }
    fn levels(stage: usize) -> Vec<LevelSlot> {
        levels_per_stage(stage).iter().map(|i| LevelSlot::new(*i)).collect()
    }
    pub fn draw(&self, d: &mut impl RaylibDraw, t: &GridTransform, assets: &Assets) {
        self.levels.iter().for_each(|l| l.draw(d, t, assets));
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        self.levels.iter_mut().for_each(|l| l.update(dt, actions));

        let still_playing = self.levels.iter().any(|ls| matches!(ls.state.status(), LevelStatus::Playing));
        if !still_playing {
            self.stage += 1;
            self.levels = Self::levels(self.stage);
        }
    }
}

struct LevelSlot {
    id: usize,
    state: LevelState,
}

impl LevelSlot {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            state: LevelState::new(LevelModel::load(id).unwrap()), // TODO
        }
    }
    pub fn draw(&self, d: &mut impl RaylibDraw, t: &GridTransform, assets: &Assets) {
        self.state.draw(d, t, assets);
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        self.state.update(dt, actions);
    }
}

fn levels_per_stage(stage: usize) -> &'static [usize] {
    match stage {
        0 => &[1],
        1 => &[2],
        2 => &[3],
        3 => &[4],
        4 => &[5, 6, 7, 8],
        _ => &[]
    }
}