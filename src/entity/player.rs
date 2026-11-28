use crate::Dir;

pub struct PlayerState {
    orientation: Dir,
    dead: bool,
}

impl PlayerState {
    pub fn new(orientation: Option<Dir>) -> Self {
        Self {
            orientation: orientation.unwrap_or(Dir::Down),
            dead: false,
        }
    }

    pub fn dir(&self) -> &Dir { &self.orientation }

    pub fn r#move(&mut self, dir: Dir) { self.orientation = dir; }

    pub fn is_dead(&self) -> bool { self.dead }

    pub fn kill(&mut self) { self.dead = true; }
}