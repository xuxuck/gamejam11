mod level;
mod entity;
mod grid;
pub mod tile;
pub mod sprite_sheet;
mod assets;

use crate::level::{LevelModel, LevelState};
use assets::Assets;
use raylib::prelude::*;

fn main() -> anyhow::Result<()> {
    let (mut rl, thread) = init()
        .size(1920, 1080)
        .title("working title")
        .build();

    let assets = Assets::load(&mut rl, &thread)?;


    rl.set_target_fps(60);

    let mut state = GameState {
        current_level: LevelState::new(Vector2::new(100.0, 200.0), Vector2::new(100.0, 100.0), LevelModel::load(1)?)
    };

    while !rl.window_should_close() {
        let messages = poll(&rl);
        state.update(rl.get_frame_time(), &messages);
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_text("Hello, world", 100, 100, 40, Color::WHITE);

        state.draw(&mut d, &assets);
    }
    Ok(())
}

fn poll(rl: &RaylibHandle) -> Vec<Action> {
    let mut messages = Vec::new();
    let binds = [
        (KeyboardKey::KEY_A, Action::Move(Dir::Left)),
        (KeyboardKey::KEY_D, Action::Move(Dir::Right)),
        (KeyboardKey::KEY_W, Action::Move(Dir::Up)),
        (KeyboardKey::KEY_S, Action::Move(Dir::Down)),
    ];
    for (key, msg) in binds {
        if rl.is_key_pressed(key) {
            messages.push(msg);
        }
    }
    messages
}

struct GameState {
    current_level: LevelState,
}

impl GameState {
    fn draw(&self, d: &mut impl RaylibDraw, assets: &Assets) {
        self.current_level.draw(d, assets);
    }

    fn update(&mut self, dt: f32, actions: &[Action]) {
        self.current_level.update(dt, actions);
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Dir { Up, Down, Left, Right }
enum Action {
    Move(Dir),
}


