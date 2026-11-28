pub mod level;
mod entity;
mod grid;
pub mod tile;
pub mod sprite_sheet;
mod assets;
mod stage;

use crate::stage::StageManager;
use assets::Assets;
use raylib::prelude::*;

fn main() -> anyhow::Result<()> {
    let (mut rl, thread) = init()
        .size(1920, 1080)
        .title("Butterfly Solution")
        .build();
    // TODO: enable before shipping
    // rl.toggle_borderless_windowed();

    let assets = Assets::load(&mut rl, &thread)?;

    rl.set_target_fps(60);

    let mut state = GameState {
        stage: StageManager::new(rl.get_screen_width() as usize, rl.get_screen_height() as usize)
    };

    while !rl.window_should_close() {
        let messages = poll(&rl);
        state.update(rl.get_frame_time(), &messages);
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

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
        (KeyboardKey::KEY_R, Action::Reset),
    ];
    for (key, msg) in binds {
        if rl.is_key_pressed(key) {
            messages.push(msg);
        }
    }
    messages
}

struct GameState {
    stage: StageManager,
}

impl GameState {
    fn draw(&self, d: &mut impl RaylibDraw, assets: &Assets) {
        self.stage.draw(d, assets);
    }

    fn update(&mut self, dt: f32, actions: &[Action]) {
        self.stage.update(dt, actions);
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Dir { Up, Down, Left, Right }
pub enum Action {
    Move(Dir),
    Reset
}


