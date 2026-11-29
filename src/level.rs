use crate::assets::Assets;
use crate::entity::{ENTITY_KEYS, Entity, EntityKind};
use crate::grid::GridTransform;
use crate::tile::{TILE_COLORS, TILE_KEYS, Tile, TileColor, TileState, requires_color};
use crate::{Action, Dir, draw_centered};
use anyhow::{Context, bail};
use raylib::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

pub struct LevelState {
    pub cells_x: usize,
    pub cells_y: usize,
    tiles: Vec<Tile>,
    entities: Vec<Entity>,
    status: LevelStatus,
    toggles: Toggles,
    death_inherited: bool,
}


pub enum LevelStatus { Playing, Dead, Win }

#[derive(Default, Copy, Clone)]
pub struct Toggles(u8);
impl Toggles {
    pub const fn from(value: u8) -> Self { Self(value) }
}

/// Prints the bits as binary, e.g. `Toggles(0b0101)`. Bit order: blue, red, green, yellow (MSB to LSB)
impl std::fmt::Debug for Toggles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Toggles({:#06b})", self.0)
    }
}
impl Toggles {
    pub fn toggle(&mut self, color: &TileColor) {
        match color {
            TileColor::Yellow => self.0 ^= 1 << 0,
            TileColor::Green => self.0 ^= 1 << 1,
            TileColor::Red => self.0 ^= 1 << 2,
            TileColor::Blue => self.0 ^= 1 << 3,
        }
    }

    pub fn is_toggled(&self, color: &TileColor) -> bool {
        match color {
            TileColor::Yellow => self.0 & (1 << 0) != 0,
            TileColor::Green => self.0 & (1 << 1) != 0,
            TileColor::Red => self.0 & (1 << 2) != 0,
            TileColor::Blue => self.0 & (1 << 3) != 0,
        }
    }
}
impl LevelState {
    pub fn new(model: LevelModel, toggles: Toggles) -> Self {
        let tiles = model.level.concat().chars().map(|slot| {
            model.entity_map.get(&slot).map_or(Tile::None, |e| Tile::from(e))
        }).collect::<Vec<Tile>>();
        let entities = model.level.concat().chars().enumerate().filter_map(|(idx, slot)| {
            let x = idx % model.w;
            let y = idx / model.w;
            let key = model.entity_map.get(&slot);
            key.and_then(|k| Entity::new(x, y, k))
        }).collect::<Vec<Entity>>();

        let mut result = Self {
            cells_x: model.w,
            cells_y: model.h,
            tiles,
            entities,
            status: LevelStatus::Playing,
            toggles,
            death_inherited: false,
        };
        result.apply_initial_toggle();
        result
    }
    pub fn draw(&self, d: &mut RaylibDrawHandle, t: &GridTransform, assets: &Assets) {
        for cells_x in 0..self.cells_x {
            for cells_y in 0..self.cells_y {
                let p = t.to_screen(Vector2::new(cells_x as f32, cells_y as f32));
                let dest = Rectangle::new(p.x, p.y, t.cell_size.x, t.cell_size.y);
                let (sprite_sheet, idx) = assets.floor((cells_x + cells_y) as u32);
                sprite_sheet.draw(d, idx, dest, Color::WHITE)
            }
        }

        self.tiles.iter().enumerate().for_each(|(idx, tile)| {
            let (x, y) = self.tile_index_to_pos(idx);
            let p = t.to_screen(Vector2::new(x as f32, y as f32));
            let target = Rectangle::new(p.x, p.y, t.cell_size.x, t.cell_size.y);
            tile.draw(d, target, assets)
        });
        self.entities.iter().for_each(|e| {
            e.draw(d, t, assets);
        });

        if matches!(self.status, LevelStatus::Dead) {
            self.draw_death_overlay(d, t);
        }
    }

    /// Banner with "You Died." and a retry hint, scaled to fit the level and centered on it
    fn draw_death_overlay(&self, d: &mut RaylibDrawHandle, t: &GridTransform) {
        const TITLE: &str = "Terminated.";
        let hint = if self.death_inherited { "Lost in an earlier stage" } else { "Press R to retry" };
        const MAX_TITLE_SIZE: i32 = 80;
        const MIN_TITLE_SIZE: i32 = 20; // hint is half of this, raylib's default font gets unreadable below 10

        let width = t.cell_size.x * self.cells_x as f32;
        let height = t.cell_size.y * self.cells_y as f32;

        // Scale both lines by the same factor so the wider one takes up at most 80% of the level width
        let widest = d.measure_text(TITLE, MAX_TITLE_SIZE).max(d.measure_text(hint, MAX_TITLE_SIZE / 2)) as f32;
        let scale = (0.8 * width / widest).min(1.0);
        let title_size = ((MAX_TITLE_SIZE as f32 * scale) as i32).max(MIN_TITLE_SIZE);
        let hint_size = title_size / 2;

        // Banner height follows the text, not the cell size
        let padding = title_size / 2;
        let gap = title_size / 4;
        let banner_height = (padding + title_size + gap + hint_size + padding) as f32;

        let center_x = (t.origin.x + width / 2.0) as i32;
        let banner_y = t.origin.y + (height - banner_height) / 2.0;
        d.draw_rectangle(
            t.origin.x as i32,
            banner_y as i32,
            width as i32,
            banner_height as i32,
            Color::BLACK.alpha(0.75),
        );

        let title_y = banner_y as i32 + padding;
        let hint_y = title_y + title_size + gap;
        let pulse = 0.75 + 0.25 * (d.get_time() / 0.4).sin() as f32;
        draw_centered(d, TITLE, center_x, title_y, title_size, Color::RED);
        draw_centered(d, hint, center_x, hint_y, hint_size, Color::WHITE.alpha(pulse));
    }

    pub fn busy(&self) -> bool { self.entities.iter().any(|e| e.is_moving()) }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        // move player
        if matches!(self.status, LevelStatus::Playing) {
            for action in actions {
                match action {
                    Action::Move(dir) => {
                        if let Some(p) = self.player_idx() {
                            self.try_move(p, *dir);
                        }
                    },
                    _ => {}
                }
            }
        }
        // update all entities
        self.entities.iter_mut().for_each(|e| e.update(dt));

        // Check win condition
        if let Some(p) = self.player_idx() {
            if matches!(self.tile_at(self.entities[p].position()), Tile::Exit(_)) {
                self.status = LevelStatus::Win;
            }
        }
    }

    // win condition
    pub fn status(&self) -> &LevelStatus { &self.status }

    /// Starts this level as lost because its parent level was lost
    pub fn inherit_death(&mut self) {
        self.status = LevelStatus::Dead;
        self.death_inherited = true;
        if let Some(p) = self.player_idx() && let EntityKind::Player(ref mut state) = self.entities[p].kind {
            state.kill();
        }
    }

    fn try_move(&mut self, entity_index: usize, dir: Dir) -> bool {
        let pos = self.entities[entity_index].position();
        let Some(target) = self.neighbour(pos, &dir) else { return false };
        if self.tile_at(target).blocks_for(&self.entities[entity_index].kind) { return false; }

        if let Some(other) = self.entity_idx_at(target) {
            if !self.entities[other].is_pushable_by(&self.entities[entity_index].kind) || !self.try_move(other, dir) {
                return false;
            }
        }
        if let Tile::Button(color) = *self.tile_at(target) {
            self.toggles.toggle(&color);
            self.toggle_color(color);
        }
        if let Tile::Button(color) = *self.tile_at(pos) {
            self.toggles.toggle(&color);
            self.toggle_color(color);
        }
        if let Tile::Spike(_, TileState::Active) = *self.tile_at(target) && let EntityKind::Player(ref mut state) = self.entities[entity_index].kind {
            state.kill();
            self.status = LevelStatus::Dead;
        }
        self.entities[entity_index].r#move(dir);
        true
    }

    fn entity_idx_at(&self, pos: (usize, usize)) -> Option<usize> {
        self.entities.iter().enumerate().find_map(|(idx, e)| if e.position() == pos { Some(idx) } else { None })
    }

    fn neighbour(&self, pos: (usize, usize), dir: &Dir) -> Option<(usize, usize)> {
        let neighbour = match dir {
            Dir::Up => (pos.0, pos.1.checked_sub(1)?),
            Dir::Down => (pos.0, pos.1 + 1),
            Dir::Left => (pos.0.checked_sub(1)?, pos.1),
            Dir::Right => (pos.0 + 1, pos.1),
        };
        if neighbour.0 < self.cells_x && neighbour.1 < self.cells_y {
            Some(neighbour)
        } else {
            None
        }
    }

    fn tile_at(&self, pos: (usize, usize)) -> &Tile { &self.tiles[pos.0 + self.cells_x * pos.1] }

    fn player_idx(&self) -> Option<usize> {
        self.entities.iter().position(|e| matches!(e.kind, EntityKind::Player(_)))
    }
    fn tile_index_to_pos(&self, idx: usize) -> (usize, usize) {
        let x = idx % self.cells_x;
        let y = idx / self.cells_x;
        (x, y)
    }

    fn toggle_color(&mut self, color: TileColor) {
        self.tiles.iter_mut().for_each(|t| {
            match t {
                Tile::Spike(c, state) | Tile::Barrier(c, state) if *c == color => *state = match state {
                    TileState::Active => TileState::Inactive,
                    TileState::Inactive => TileState::Active,
                },
                _ => {}
            }
        })
    }
    pub fn toggles(&self) -> &Toggles { &self.toggles }

    fn apply_initial_toggle(&mut self) {
        [TileColor::Blue, TileColor::Green, TileColor::Red, TileColor::Yellow].into_iter().for_each(|color| {
            if self.toggles.is_toggled(&color) {
                self.toggle_color(color);
            }
        });
    }
}

#[derive(Deserialize)]
pub struct LevelModel {
    w: usize,
    h: usize,
    #[serde(rename = "entities")]
    entity_map: HashMap<char, EntityModel>,
    level: Vec<String>
}
#[derive(Deserialize)]
pub struct EntityModel {
    pub r#type: String,
    orientation: Option<String>,
    pub color: Option<String>,
    state: Option<String>,
}
impl LevelModel {
    pub fn load(idx: usize) -> anyhow::Result<Self> {
        let text = crate::assets::read_str(&format!("levels/{idx}.json"))?;
        let level: LevelModel = serde_json::from_str(&text)?;
        level.validate().with_context(|| format!("invalid level {idx}"))?;
        Ok(level)
    }

    fn validate(&self) -> anyhow::Result<()> {
        // TODO: Add further input validation
        for (ch, model) in &self.entity_map {
            let ty = model.r#type.as_str();
            // TODO: use binary search
            if !(ENTITY_KEYS.contains(&ty) || TILE_KEYS.contains(&ty)) {
                bail!("'{ch}': illegal entity key: {ty}");
            }
            if let Some(orientation) = &model.orientation {
                if model.orientation().is_none() {
                    bail!("'{ch}' ({ty}): invalid orientation '{orientation}'");
                }
            }
            if requires_color(ty) {
                match model.color.as_deref() {
                    None => bail!("'{ch}' ({ty}): missing color"),
                    Some(color) if !TILE_COLORS.contains(&color) => {
                        bail!("'{ch}' ({ty}): invalid color '{color}'")
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }
    pub fn width(&self) -> usize { self.w }
    pub fn height(&self) -> usize { self.h }
}

impl EntityModel {
    pub(crate) fn orientation(&self) -> Option<Dir> {
        self.orientation.as_deref().and_then(|o| match o {
            "up" => Some(Dir::Up),
            "down" => Some(Dir::Down),
            "left" => Some(Dir::Left),
            "right" => Some(Dir::Right),
            _ => None,
        })
    }
    pub fn state(&self) -> Option<TileState> {
        self.state.as_deref().and_then(|state| match state {
            "active" => Some(TileState::Active),
            "inactive" => Some(TileState::Inactive),
            _ => None,
        })
    }
}


#[cfg(test)]
mod test {
    use crate::level::{LevelModel, Toggles};
    use crate::tile::TileColor;

    #[test]
    fn test_toggles_debug_is_binary() {
        let mut t = Toggles::default();
        assert_eq!(format!("{t:?}"), "Toggles(0b0000)");
        t.toggle(&TileColor::Yellow);
        t.toggle(&TileColor::Red);
        assert_eq!(format!("{t:?}"), "Toggles(0b0101)");
    }

    fn parse(entities: &str) -> LevelModel {
        let json = format!(r#"{{ "w": 1, "h": 1, "entities": {{ {entities} }}, "level": [" "] }}"#);
        serde_json::from_str(&json).expect("failed to parse test level")
    }

    #[test]
    fn test_validate_accepts_valid_entities() {
        let level = parse(r#"
            "p": { "type": "player", "orientation": "up" },
            "R": { "type": "spikes", "color": "red" },
            "B": { "type": "barrier", "color": "blue" },
            "w": { "type": "wall" }
        "#);
        assert!(level.validate().is_ok());
    }

    #[test]
    fn test_validate_rejects_invalid_orientation() {
        let level = parse(r#""e": { "type": "exit", "orientation": "top" }"#);
        assert!(level.validate().is_err());
    }

    #[test]
    fn test_validate_rejects_missing_color() {
        assert!(parse(r#""R": { "type": "spikes" }"#).validate().is_err());
        assert!(parse(r#""B": { "type": "barrier" }"#).validate().is_err());
    }

    #[test]
    fn test_validate_rejects_invalid_color() {
        assert!(parse(r#""R": { "type": "spikes", "color": "bleu" }"#).validate().is_err());
        assert!(parse(r#""B": { "type": "barrier", "color": "Red" }"#).validate().is_err());
    }

    #[test]
    fn test_all_levels_valid() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/levels");
        for entry in std::fs::read_dir(dir).expect("failed to read levels dir") {
            let path = entry.unwrap().path();
            let Some(idx) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse().ok()) else { continue };
            if let Err(e) = LevelModel::load(idx) {
                panic!("{}: {e:#}", path.display());
            }
        }
    }

    #[test]
    fn test_level_load() {
        let text = crate::assets::read_str("levels/1.json").expect("failed to read level file");
        let level: LevelModel = serde_json::from_str(&text).expect("failed to parse level");

        assert_eq!(level.level.len(), level.h, "row count != h");
        for (i, row) in level.level.iter().enumerate() {
            assert_eq!(row.chars().count(), level.w, "row {i} width != w");
        }
    }
}