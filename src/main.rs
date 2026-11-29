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
const TITLE: &str = "Butterfly Solution";
const PAUSE: &str = "Pause";
const FONT_SIZE: i32 = 40;
fn main() -> anyhow::Result<()> {
    let (mut rl, thread) = init()
        .size(1920, 1080)
        .title(TITLE)
        .build();
    rl.set_exit_key(None);
    // TODO: enable before shipping
    // rl.toggle_borderless_windowed();

    let audio = RaylibAudio::init_audio_device().ok();
    let track_bytes = crate::assets::read("audio/main_theme.mp3")?;
    let track = match &audio {
        Some(audio) => {
            // raylib expects the file type with a leading dot
            let mut track = audio.new_music_from_memory(".mp3", &track_bytes)?;
            track.set_looping(true);
            track.play_stream();
            Some(track)
        }
        None => {
            eprintln!("WARNING: AUDIO: no audio device, continuing without sound");
            None
        }
    };



    let assets = Assets::load(&mut rl, &thread)?;

    rl.set_target_fps(60);

    let mut state = GameState {
        stage: StageManager::new(rl.get_screen_width() as usize, rl.get_screen_height() as usize),
        status: GameStatus::MainMenu,
    };

    while !rl.window_should_close() {
        if let Some(track) = &track {
            track.update_stream();
        }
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
        (KeyboardKey::KEY_ESCAPE, Action::PlayPause),
        (KeyboardKey::KEY_SPACE, Action::Start),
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
    status: GameStatus,
}
enum GameStatus { MainMenu, Playing, Pause }

impl GameState {
    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        match self.status {
            GameStatus::MainMenu => {
                let width = self.stage.width() as i32;
                draw_centered(d, TITLE, width / 2, 200, FONT_SIZE * 2, Color::WHITE);
                draw_centered(d, "Press Space to start", width / 2, 300, FONT_SIZE, Color::WHITE.alpha(0.75 + 0.25 * (d.get_time() / 0.25).sin() as f32));
                //d.draw_text(TITLE, (width - self.title_width) / 2, 200, FONT_SIZE, Color::WHITE);
                d.draw_text("Controlls:", width / 4, 400, FONT_SIZE, Color::WHITE);
                d.draw_text("    Move: A W S D", width / 4, 440, FONT_SIZE, Color::WHITE);
                d.draw_text("    Play/Pause: ESC", width / 4, 480, FONT_SIZE, Color::WHITE);

                d.draw_text("    Retry Stage: R", width / 4, 520, FONT_SIZE, Color::WHITE);
            }
            GameStatus::Playing => self.stage.draw(d, assets),
            GameStatus::Pause => {
                let width = self.stage.width() as i32;
                draw_centered(d, "Pause", width / 2, 200, FONT_SIZE * 2, Color::WHITE);
                draw_centered(d, "ESC to continue", width / 2, 300, FONT_SIZE, Color::WHITE.alpha(0.75 + 0.25 * (d.get_time() / 0.25).sin() as f32));
            }
        }
    }

    fn update(&mut self, dt: f32, actions: &[Action]) {
        match self.status {
            GameStatus::MainMenu => {
                for action in actions {
                    if matches!(action, Action::Start) {
                        self.status = GameStatus::Playing;
                    }
                }
            }
            GameStatus::Playing => {
                for action in actions {
                    if matches!(action, Action::PlayPause) {
                        self.status = GameStatus::Pause;
                        return;
                    }
                }
                self.stage.update(dt, actions)
            },
            GameStatus::Pause => {
                for action in actions {
                    if matches!(action, Action::PlayPause) {
                        self.status = GameStatus::Playing;
                    }
                }
            }
        }
    }
}
pub fn draw_centered(d: &mut RaylibDrawHandle, text: &str, center_x: i32, y: i32, size: i32, color: Color) {
    d.draw_text(text, center_x - d.measure_text(text, size) / 2, y, size, color);
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Dir { Up, Down, Left, Right }
pub enum Action {
    Move(Dir),
    Reset,
    PlayPause,
    Start,
}