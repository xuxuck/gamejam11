use crate::assets::Assets;
use crate::grid::GridTransform;
use crate::level::{LevelModel, LevelState, LevelStatus, Toggles};
use crate::{Action, draw_centered};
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
        result.levels = result.levels(stage, &[]);
        result
    }

    /// Toggles for restarting the current stage: every slot keeps what it inherited
    fn reset_toggles(&self) -> Vec<Toggles> {
        self.levels.iter().map(|l| l.parent_toggles).collect()
    }

    /// Toggles for `next_stage`: every slot inherits the final toggles of its parent slot
    fn inherited_toggles(&self, next_stage: usize) -> Vec<Toggles> {
        let carries: Vec<Toggles> = self.levels.iter().map(|l| *l.state.toggles()).collect();
        levels_per_stage(next_stage).iter()
            .map(|def| carries.get(def.parent).copied().unwrap_or_default())
            .collect()
    }

    /// Builds the slots of `stage`. `inherited[i]` are the initial toggles of slot `i` (default if missing)
    fn levels(&self, stage: usize, inherited: &[Toggles]) -> Vec<LevelSlot> {
        let levels = levels_per_stage(stage);
        let count = levels.len();
        let split = split(count);
        let w = self.width as f32 / split.1 as f32;
        let h = self.height as f32 / split.0 as f32;
        let models: Vec<_> = levels.iter().map(|def| {
            LevelModel::load(def.id).unwrap()
        }).collect();
        let max_cells_x = models.iter().map(|m| m.width()).max().unwrap_or(0);
        let max_cells_y = models.iter().map(|m| m.height()).max().unwrap_or(0);
        let cell_size = f32::min(w / max_cells_x as f32, h / max_cells_y as f32);
        levels.iter().zip(models).enumerate().map(|(idx, (def, model))| {
            let x = idx % split.1;
            let y = idx / split.1;
            let t = GridTransform { origin: Vector2::new(w * x as f32, h * y as f32), cell_size: Vector2::new(cell_size, cell_size) };
            let toggles = inherited.get(idx).copied().unwrap_or_default();
            LevelSlot::new(def, LevelState::new(model, toggles), t, toggles)
        }).collect()
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        self.levels.iter().for_each(|l| l.draw(d, assets));
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        for action in actions {
            if matches!(action, Action::Reset) {
                self.levels = self.levels(self.stage, &self.reset_toggles());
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
            let next_levels = self.levels(self.stage, &self.inherited_toggles(self.stage));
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
    word: Option<&'static str>,
    /// 0 to 1
    reveal_progress: f32,
}

impl LevelSlot {
    pub fn new(def: &LevelDef<'static>, state: LevelState, transform: GridTransform, toggles: Toggles) -> Self {
        println!("INFO: LEVEL: Starting level {} with initial toggles {toggles:?}", def.id);
        Self {
            id: def.id,
            state,
            transform,
            parent_toggles: toggles,
            word: def.message,
            reveal_progress: 0.0,
        }
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        self.state.draw(d, &self.transform, assets);
        if let Some(word) = self.word {
            let width = (self.transform.cell_size.x * self.state.cells_x as f32) as i32;
            let height = (self.transform.cell_size.y * self.state.cells_y as f32) as i32;
            d.draw_rectangle(
                self.transform.origin.x as i32,
                self.transform.origin.y as i32,
                width,
                height,
                Color::WHITE.alpha(self.reveal_progress),
            );
            let fs = 40;
            draw_centered(d, word,
                          self.transform.origin.x as i32 + width / 2,
                          self.transform.origin.y as i32 + (height - fs) / 2,
                          fs, Color::BLACK.alpha(self.reveal_progress),
            );
        }
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        self.state.update(dt, actions);
        if matches!(self.state.status(), LevelStatus::Win) && self.word.is_some() {
            self.reveal_progress = (self.reveal_progress + dt / 4.0).clamp(0.0, 1.0);
        }
    }

    pub fn busy(&self) -> bool { self.state.busy() }
}
struct LevelDef<'a> {
    pub id: usize,
    /// Slot index in the previous stage this level inherits its toggles from
    pub parent: usize,
    pub message: Option<&'a str>,
}
impl LevelDef<'static> {
    pub const fn new(parent: usize, id: usize) -> Self {
        Self { id, parent, message: None }
    }

    pub const fn new_with_message(parent: usize, id: usize, message: &'static str) -> Self {
        Self { id, parent, message: Some(message) }
    }
}
const LEVELS_PER_STAGE: [&[LevelDef]; 5] = [
    &[LevelDef::new(0, 1)],
    &[LevelDef::new(0, 2)],
    &[LevelDef::new(0, 3)],
    &[LevelDef::new(0, 4)],
    &[LevelDef::new(0, 5)]
];
fn levels_per_stage(stage: usize) -> &'static [LevelDef<'static>] {
    match LEVELS_PER_STAGE.get(stage) {
        Some(levels) => levels,
        None => &[],
    }
}