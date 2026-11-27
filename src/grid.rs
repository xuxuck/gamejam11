use raylib::prelude::*;
#[derive(Clone, Copy)]
pub struct GridTransform {
    pub origin: Vector2,
    pub cell_size: Vector2,
}

impl GridTransform {
    /// Grid coords (in cells, may be fractional) -> screen pixels
    pub fn to_screen(&self, grid: Vector2) -> Vector2 {
        self.origin + Vector2::new(grid.x * self.cell_size.x, grid.y * self.cell_size.y)
    }
    /// Center of a cell in screen pixels
    pub fn cell_center(&self, grid: Vector2) -> Vector2 {
        self.to_screen(grid + Vector2::new(0.5, 0.5))
    }
}