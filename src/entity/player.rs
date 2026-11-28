use crate::Dir;

pub struct PlayerState {
    dir: Dir,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            dir: Dir::Down,
        }
    }

    pub fn dir(&self) -> &Dir { &self.dir }

    pub fn r#move(&mut self, dir: Dir) { self.dir = dir; }
}