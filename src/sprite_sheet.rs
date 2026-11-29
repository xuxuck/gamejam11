use anyhow::Context;
use raylib::prelude::*;

pub struct SpriteSheet {
    texture: Texture2D,
    tile_w: f32,
    tile_h: f32,
    cols: u32,
}

impl SpriteSheet {
    /// Loads a sprite sheet from PNG bytes
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread, png: &[u8], tile_w: u32, tile_h: u32) -> anyhow::Result<Self> {
        let image = Image::load_image_from_mem(".png", png).context("Failed to decode spritesheet")?;
        let texture = rl.load_texture_from_image(thread, &image).context("Failed to load spritesheet")?;
        texture.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
        let cols = texture.width() as u32 / tile_w;
        Ok(Self { texture, tile_w: tile_w as f32, tile_h: tile_h as f32, cols })
    }

    /// Source rect of sprite `index`, counted left-to-right, top-to-bottom
    fn source(&self, index: u32) -> Rectangle {
        let col = index % self.cols;
        let row = index / self.cols;
        Rectangle::new(col as f32 * self.tile_w, row as f32 * self.tile_h, self.tile_w, self.tile_h)
    }

    pub fn draw(&self, d: &mut impl RaylibDraw, index: u32, dest: Rectangle, tint: Color) {
        d.draw_texture_pro(&self.texture, self.source(index), dest, Vector2::zero(), 0.0, tint);
    }

}