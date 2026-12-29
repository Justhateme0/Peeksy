use crate::{
    style::{Theme, rect, tint},
    system::{Desktop, Monitor, Pixels},
};
use eframe::egui::*;
use image::{ImageBuffer, Rgba, RgbaImage, imageops};

pub struct Glass {
    bounds: Rect,
    // Small, already softened BGRA image for changing the strength in Settings.
    base: RgbaImage,
    texture: TextureHandle,
}

impl Glass {
    pub fn from_frame(
        ctx: &Context,
        monitor: &Monitor,
        pixels: &Pixels,
        level: usize,
    ) -> Option<Self> {
        let b = monitor.bounds;
        let bounds = rect(
            b.left as f32,
            b.top as f32,
            pixels.w as f32,
            pixels.h as f32,
        );
        let frame = ImageBuffer::<Rgba<u8>, _>::from_raw(
            pixels.w as u32,
            pixels.h as u32,
            pixels.bgra.as_slice(),
        )?;
        let size = (bounds.size() / (6. * monitor.scale))
            .round()
            .max(Vec2::splat(1.));
        let small = imageops::thumbnail(&frame, size.x as u32, size.y as u32);
        let base = imageops::fast_blur(&small, 1.8);
        let texture = ctx.load_texture("backdrop", filtered(&base, level), TextureOptions::LINEAR);
        Some(Self {
            bounds,
            base,
            texture,
        })
    }

    pub fn set_strength(&mut self, level: usize) {
        self.texture
            .set(filtered(&self.base, level), TextureOptions::LINEAR);
    }

    // Anchor the texture to physical desktop coordinates, including negative monitor origins.
    fn uv(&self, area: Rect, origin: Pos2, scale: f32) -> Rect {
        let point = |p: Pos2| {
            ((origin - self.bounds.min + p.to_vec2() * scale) / self.bounds.size()).to_pos2()
        };
        Rect::from_min_max(point(area.min), point(area.max))
    }
}

fn filtered(base: &RgbaImage, level: usize) -> ColorImage {
    let softened;
    let image = match level {
        2 | 3 => {
            softened = imageops::fast_blur(base, if level == 2 { 3.6 } else { 6.8 });
            &softened
        }
        _ => base,
    };
    let colors = image
        .pixels()
        .map(|p| {
            let [b, g, r, _] = p.0.map(f32::from);
            let luma = r * 0.2126 + g * 0.7152 + b * 0.0722;
            let vivid = |v: f32| (luma + (v - luma) * 1.55).round() as u8;
            Color32::from_rgb(vivid(r), vivid(g), vivid(b))
        })
        .collect();
    ColorImage::new([image.width() as usize, image.height() as usize], colors)
}

pub fn surface(
    ui: &Ui,
    desk: &Desktop,
    glass: Option<&Glass>,
    area: Rect,
    radius: u8,
    theme: Theme,
) {
    let paint = ui.painter();
    let mut fill = theme.bg;
    let mut rim = theme.line;
    if let Some(glass) = glass {
        let uv = glass.uv(area, desk.origin(), ui.ctx().pixels_per_point());
        if uv.intersects(Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))) {
            paint.add(
                epaint::RectShape::filled(area, radius, Color32::WHITE)
                    .with_texture(glass.texture.id(), uv),
            );
            fill = tint(theme.bg, if theme.dark { 162 } else { 183 });
            rim = Color32::from_white_alpha(if theme.dark { 56 } else { 170 });
        }
    }
    paint.rect(
        area,
        radius,
        fill,
        Stroke::new(1.0_f32, rim),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_uniform_neutral_backdrops_opaque() {
        let base = RgbaImage::from_pixel(100, 25, Rgba([110, 110, 110, 0]));
        for level in 1..=3 {
            let frame = filtered(&base, level);
            assert!(frame.pixels.iter().all(|&p| p == Color32::from_gray(110)));
        }
    }

    #[test]
    fn stronger_blur_spreads_color_across_an_edge() {
        let base = RgbaImage::from_fn(160, 50, |x, _| {
            Rgba([0, 0, if x < 80 { 0 } else { 240 }, 0])
        });
        let red = [1, 2, 3].map(|level| filtered(&base, level)[(75, 20)].r());
        assert!(red[0] < red[1] && red[1] < red[2]);
    }
}
