use bridge_css::Color;
use bridge_layout::{Command, DisplayList, Rect, TextMeasure};
use fontdue::{Font, FontSettings, Metrics};
use image::{ImageReader, RgbaImage};
use std::{collections::HashMap, io::Cursor};

pub struct Painter {
    regular: Font,
    bold: Font,
    glyphs: HashMap<(char, u16, bool), (Metrics, Vec<u8>)>,
}
impl Painter {
    pub fn new(regular: &[u8], bold: &[u8]) -> Result<Self, String> {
        Ok(Self {
            regular: Font::from_bytes(regular, FontSettings::default()).map_err(str::to_owned)?,
            bold: Font::from_bytes(bold, FontSettings::default()).map_err(str::to_owned)?,
            glyphs: HashMap::new(),
        })
    }
    pub fn fill(buffer: &mut [u32], w: usize, h: usize, r: Rect, color: Color, clip_top: usize) {
        if color.3 == 0 || buffer.len() < w.saturating_mul(h) {
            return;
        }
        let x0 = (r.x.max(0.0) as usize).min(w);
        let x1 = ((r.x + r.width).max(0.0) as usize).min(w);
        let y0 = (r.y.max(clip_top as f32) as usize).min(h);
        let y1 = ((r.y + r.height).max(0.0) as usize).min(h);
        for y in y0..y1 {
            for x in x0..x1 {
                Self::blend(&mut buffer[y * w + x], color, 255);
            }
        }
    }
    fn blend(pixel: &mut u32, color: Color, coverage: u8) {
        let a = color.3 as u32 * coverage as u32 / 255;
        let inverse = 255 - a;
        let r = (color.0 as u32 * a + ((*pixel >> 16) & 255) * inverse) / 255;
        let g = (color.1 as u32 * a + ((*pixel >> 8) & 255) * inverse) / 255;
        let b = (color.2 as u32 * a + (*pixel & 255) * inverse) / 255;
        *pixel = (r << 16) | (g << 8) | b;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        buffer: &mut [u32],
        w: usize,
        h: usize,
        x: f32,
        y: f32,
        text: &str,
        size: f32,
        bold: bool,
        color: Color,
        clip_top: usize,
    ) {
        if buffer.len() < w.saturating_mul(h) {
            return;
        }
        let size = size.clamp(4.0, 128.0).round();
        let font = if bold { &self.bold } else { &self.regular };
        let ascent = font
            .horizontal_line_metrics(size)
            .map(|m| m.ascent)
            .unwrap_or(size);
        let mut pen = x;
        for ch in text.chars() {
            let (m, bitmap) = self
                .glyphs
                .entry((ch, size as u16, bold))
                .or_insert_with(|| font.rasterize(ch, size));
            let gx = pen as i32 + m.xmin;
            let gy = (y + ascent) as i32 - m.ymin - m.height as i32;
            for row in 0..m.height {
                let py = gy + row as i32;
                if py < clip_top as i32 || py >= h as i32 {
                    continue;
                }
                for col in 0..m.width {
                    let px = gx + col as i32;
                    if px < 0 || px >= w as i32 {
                        continue;
                    }
                    Self::blend(
                        &mut buffer[py as usize * w + px as usize],
                        color,
                        bitmap[row * m.width + col],
                    );
                }
            }
            pen += m.advance_width;
        }
    }
    pub fn paint(
        &mut self,
        list: &DisplayList,
        images: &HashMap<String, RgbaImage>,
        buffer: &mut [u32],
        size: (usize, usize),
        scroll: f32,
        top: usize,
    ) {
        let (w, h) = size;
        for command in &list.commands {
            let moved = |r: &Rect| Rect {
                y: r.y - scroll + top as f32,
                ..*r
            };
            match command {
                Command::Fill { rect, color } => Self::fill(buffer, w, h, moved(rect), *color, top),
                Command::Text {
                    rect,
                    text,
                    size,
                    bold,
                    color,
                    href,
                } => {
                    let r = moved(rect);
                    if r.y + r.height < top as f32 || r.y > h as f32 {
                        continue;
                    }
                    self.text(buffer, w, h, r.x, r.y, text, *size, *bold, *color, top);
                    if href.is_some() {
                        Self::fill(
                            buffer,
                            w,
                            h,
                            Rect {
                                x: r.x,
                                y: r.y + size + 2.0,
                                width: r.width,
                                height: 1.0,
                            },
                            *color,
                            top,
                        );
                    }
                }
                Command::Image { rect, src, alt, .. } => {
                    let r = moved(rect);
                    if let Some(img) = images.get(src) {
                        let x0 = (r.x.max(0.0) as usize).min(w);
                        let x1 = ((r.x + r.width).max(0.0) as usize).min(w);
                        let y0 = (r.y.max(top as f32) as usize).min(h);
                        let y1 = ((r.y + r.height).max(0.0) as usize).min(h);
                        for y in y0..y1 {
                            for x in x0..x1 {
                                let ix = (((x as f32 - r.x) / r.width * img.width() as f32) as u32)
                                    .min(img.width() - 1);
                                let iy = (((y as f32 - r.y) / r.height * img.height() as f32)
                                    as u32)
                                    .min(img.height() - 1);
                                let p = img.get_pixel(ix, iy);
                                Self::blend(
                                    &mut buffer[y * w + x],
                                    Color(p[0], p[1], p[2], p[3]),
                                    255,
                                );
                            }
                        }
                    } else {
                        Self::fill(buffer, w, h, r, Color(227, 235, 240, 255), top);
                        self.text(
                            buffer,
                            w,
                            h,
                            r.x + 8.0,
                            r.y + 8.0,
                            alt,
                            13.0,
                            false,
                            Color(80, 99, 113, 255),
                            top,
                        );
                    }
                }
            }
        }
    }
}
impl TextMeasure for Painter {
    fn width(&self, text: &str, size: f32, bold: bool) -> f32 {
        let font = if bold { &self.bold } else { &self.regular };
        text.chars()
            .map(|c| {
                font.metrics(c, size.clamp(4.0, 128.0).round())
                    .advance_width
            })
            .sum()
    }
}
pub fn decode_image(bytes: &[u8]) -> Result<RgbaImage, String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
    if img.width() == 0 || img.height() == 0 {
        return Err("empty image".into());
    }
    Ok(img)
}
pub fn save_png(path: &std::path::Path, buffer: &[u32], w: usize, h: usize) -> Result<(), String> {
    let bytes: Vec<u8> = buffer
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255])
        .collect();
    image::save_buffer(path, &bytes, w as u32, h as u32, image::ColorType::Rgba8)
        .map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_and_blends() {
        let mut b = vec![0xffffff; 16];
        Painter::fill(
            &mut b,
            4,
            4,
            Rect {
                x: -2.0,
                y: -2.0,
                width: 4.0,
                height: 4.0,
            },
            Color(0, 0, 0, 128),
            1,
        );
        assert_eq!(b[0], 0xffffff);
        assert_eq!(b[4], 0x7f7f7f);
        assert_eq!(b[6], 0xffffff);
    }
    #[test]
    fn invalid_image_is_error() {
        assert!(decode_image(b"not an image").is_err());
    }
}
