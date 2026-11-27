use raylib::prelude::*;

fn main() {
    let (mut rl, thread) = init()
        .size(1920, 1080)
        .title("working title")
        .build();

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_text("Hello, world", 100, 100, 40, Color::WHITE);
    }
}
