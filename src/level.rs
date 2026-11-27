use crate::Action;
use crate::assets::Assets;
use crate::entity::{ENTITY_KEYS, Entity, EntityKind};
use crate::grid::GridTransform;
use crate::tile::Tile;
use anyhow::bail;
use raylib::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

pub struct LevelState {
    pos: Vector2,
    cells_x: usize,
    cells_y: usize,
    cell_size: Vector2,
    tiles: Vec<Tile>,
    entities: Vec<Entity>
}


impl LevelState {
    pub fn new(pos: Vector2, cell_size: Vector2, model: LevelModel) -> Self {
        let tiles = model.level.concat().chars().map(|slot| {
            model.entity_map.get(&slot).map_or(Tile::None, |e|Tile::from(e.as_str()))
        }).collect::<Vec<Tile>>();
        let entities = model.level.concat().chars().enumerate().filter_map(|(idx, slot)| {
            let x = idx % model.w;
            let y = idx / model.h;
            let key = model.entity_map.get(&slot);
            key.and_then(|k| Entity::new(x, y, k))
        }).collect::<Vec<Entity>>();

        Self {
            pos,
            cells_x: model.w,
            cells_y: model.h,
            tiles,
            entities,
            cell_size,
        }
    }
    pub fn draw(&self, d: &mut impl RaylibDraw, assets: &Assets) {
        for cells_x in 0..self.cells_x {
            for cells_y in 0..self.cells_y {
                let p = self.transform().to_screen(Vector2::new(cells_x as f32, cells_y as f32));
                let dest = Rectangle::new(p.x, p.y, self.cell_size.x, self.cell_size.y);
                let (sprite_sheet, idx) = assets.floor((cells_x + cells_y) as u32);
                sprite_sheet.draw(d, idx, dest, Color::WHITE)
            }
        }
        self.draw_grid(d);
        self.entities.iter().for_each(|e| {
            e.draw(d, &self.transform(), assets);
        });
    }

    pub fn update(&mut self, dt: f32, actions: &[Action]) {
        self.entities.iter_mut().for_each(|e| {
            for action in actions {
                match &e.kind {
                    EntityKind::Player(_) => match action {
                        Action::Move(dir) => {
                            if !e.is_moving() {
                                e.r#move(*dir);
                            }
                        },
                    }
                    _ => {}
                }
            }
        });
        self.entities.iter_mut().for_each(|e| e.update(dt));
    }
    fn draw_grid(&self, d: &mut impl RaylibDraw) {
        draw_grid(d, self.pos, self.cell_size, self.cells_x, self.cells_y);
    }

    fn transform(&self) -> GridTransform {
        GridTransform { origin: self.pos, cell_size: self.cell_size }
    }
    fn try_move() -> bool {
        true
    }
}


impl From<LevelModel> for LevelState {
    fn from(level: LevelModel) -> Self {
        Self {
            pos: Vector2::default(),
            cells_x: level.w,
            cells_y: level.h,
            cell_size: Vector2::default(),

            tiles: vec![],
            entities: vec![],
        }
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

#[derive(Deserialize)]
pub struct LevelModel {
    w: usize,
    h: usize,
    #[serde(rename = "entities")]
    entity_map: HashMap<char, String>,
    level: Vec<String>
}

impl LevelModel {
    pub fn load(idx: usize) -> anyhow::Result<Self> {
        let path = format!("{}/assets/levels/{idx}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path)?;
        let level: LevelModel = serde_json::from_str(&text)?;

        if !level.entity_map.values().any(|v| {
            ENTITY_KEYS.contains(&v.as_str()) || ENTITY_KEYS.contains(&v.as_str())
        }) { bail!("Illegal entity key"); };
        Ok(level)
    }
}

#[cfg(test)]
mod test {
    use crate::level::LevelModel;

    #[test]
    fn test_level_load() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/levels/1.json");
        let text = std::fs::read_to_string(path).expect("failed to read level file");
        let level: LevelModel = serde_json::from_str(&text).expect("failed to parse level");

        assert_eq!(level.entity_map[&'p'], "player");
        assert_eq!(level.level.len(), level.h, "row count != h");
        for (i, row) in level.level.iter().enumerate() {
            assert_eq!(row.chars().count(), level.w, "row {i} width != w");
        }
    }
}