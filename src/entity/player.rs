use crate::Dir;

pub struct PlayerState {
    pub dir: Dir,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            dir: Dir::Down,
        }
    }


    pub fn r#move(&mut self, dir: Dir) { self.dir = dir; }
}