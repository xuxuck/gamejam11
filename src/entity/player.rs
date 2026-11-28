use crate::Dir;

pub struct PlayerState {
    orientation: Dir,
}

impl PlayerState {
    pub fn new(orientation: Option<Dir>) -> Self {
        Self {
            orientation: orientation.unwrap_or(Dir::Down),
        }
    }

    pub fn dir(&self) -> &Dir { &self.orientation }

    pub fn r#move(&mut self, dir: Dir) { self.orientation = dir; }
}