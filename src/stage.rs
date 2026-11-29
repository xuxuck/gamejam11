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

    /// Deaths for restarting the current stage: inherited deaths stay, everything else is reset
    fn reset_deaths(&self) -> Vec<bool> {
        self.levels.iter().map(|l| l.death_inherited).collect()
    }

    /// Deaths for `next_stage`: a slot starts dead if its parent slot is dead (lost or inherited)
    fn inherited_deaths(&self, next_stage: usize) -> Vec<bool> {
        levels_per_stage(next_stage).iter()
            .map(|def| self.levels.get(def.parent)
                .is_some_and(|parent| matches!(parent.state.status(), LevelStatus::Dead)))
            .collect()
    }

    /// Builds the slots of `stage`. Slot `i` starts dead if `inherited_deaths[i]` is true (alive if missing)
    fn levels(&self, stage: usize, inherited_deaths: &[bool]) -> Vec<LevelSlot> {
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
            // Center the level in its slot: split the unused space evenly on both sides
            let level_w = model.width() as f32 * cell_size;
            let level_h = model.height() as f32 * cell_size;
            let origin = Vector2::new(
                (w * x as f32 + (w - level_w) / 2.0).floor(),
                (h * y as f32 + (h - level_h) / 2.0).floor(),
            );
            let t = GridTransform { origin, cell_size: Vector2::new(cell_size, cell_size) };
            let death_inherited = inherited_deaths.get(idx).copied().unwrap_or(false);
            LevelSlot::new(def, LevelState::new(model, def.initial_toggles), t, death_inherited)
        }).collect()
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        self.levels.iter().for_each(|l| l.draw(d, assets));
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        for action in actions {
            if matches!(action, Action::Reset) {
                self.levels = self.levels(self.stage, &self.reset_deaths());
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
            let next_levels = self.levels(self.stage, &self.inherited_deaths(self.stage));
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
    death_inherited: bool,
    word: Option<&'static str>,
    /// 0 to 1
    reveal_progress: f32,
}

impl LevelSlot {
    pub fn new(def: &LevelDef<'static>, mut state: LevelState, transform: GridTransform, death_inherited: bool) -> Self {
        println!("INFO: LEVEL: Starting level {} with initial toggles {:?}, inherited death: {death_inherited}", def.id, def.initial_toggles);
        if death_inherited {
            state.inherit_death();
        }
        Self {
            id: def.id,
            state,
            transform,
            death_inherited,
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
                Color::BLACK.alpha(self.reveal_progress),
            );
            let fs = 40;
            draw_centered(d, word,
                          self.transform.origin.x as i32 + width / 2,
                          self.transform.origin.y as i32 + (height - fs) / 2,
                          fs, Color::WHITE.alpha(self.reveal_progress),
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
    /// Slot index in the previous stage. If that slot is dead when the stage advances, this one starts dead
    pub parent: usize,
    pub initial_toggles: Toggles,
    pub message: Option<&'a str>,
}
impl LevelDef<'static> {
    pub const fn new(parent: usize, id: usize, toggles: u8) -> Self {
        Self { id, parent, initial_toggles: Toggles::from(toggles), message: None }
    }

    pub const fn new_with_message(parent: usize, id: usize, toggles: u8, message: &'static str) -> Self {
        Self { id, parent, initial_toggles: Toggles::from(toggles), message: Some(message) }
    }
}

// blue, red, green, yellow
const LEVELS_PER_STAGE: [&[LevelDef]; 7] = [
    &[LevelDef::new(0, 1, 0)],
    &[LevelDef::new(0, 2, 0)],
    &[LevelDef::new(0, 3, 0)],
    &[LevelDef::new(0, 4, 0)],
    &[LevelDef::new(0, 5, 0b1010), LevelDef::new(0, 5, 0b0110)],
    &[LevelDef::new(0, 7, 0b1000), LevelDef::new(1, 6, 0b0100),
        LevelDef::new(0, 7, 0b1011), LevelDef::new(1, 7, 0b0100)],
    &[LevelDef::new_with_message(0, 8, 0b1110, "Within\n\n\nOf"), LevelDef::new_with_message(1, 10, 0b0100, "The\n\n\nAll"), LevelDef::new_with_message(0, 8, 0b1100, "Vast\n\n\nPossible"), LevelDef::new_with_message(1, 10, 0b0000, "Infinity\n\n\nWorlds"),
        LevelDef::new_with_message(2, 8, 0b1011, "We\n\n\nAnswer"), LevelDef::new_with_message(3, 8, 0b0100, "Will\n\n\nFor"), LevelDef::new_with_message(2, 8, 0b1111, "Find\n\n\nHumanities"), LevelDef::new_with_message(3, 9, 0b0100, "The\n\n\nSurvival")]
];
fn levels_per_stage(stage: usize) -> &'static [LevelDef<'static>] {
    match LEVELS_PER_STAGE.get(stage) {
        Some(levels) => levels,
        None => &[],
    }
}

#[cfg(test)]
mod test {
    use super::LEVELS_PER_STAGE;

    /// Every parent must exist, and every slot must have a child. Otherwise a won level would have no
    /// successor, and a stage could consist of inherited deaths only, which R can't reset
    #[test]
    fn test_parents_are_valid_and_every_slot_has_a_child() {
        for (stage, pair) in LEVELS_PER_STAGE.windows(2).enumerate() {
            let (prev, next) = (pair[0], pair[1]);
            for (i, def) in next.iter().enumerate() {
                assert!(def.parent < prev.len(), "stage {}: slot {i} has invalid parent {}", stage + 1, def.parent);
            }
            for p in 0..prev.len() {
                assert!(next.iter().any(|def| def.parent == p), "stage {stage}: slot {p} has no child");
            }
        }
    }
}
