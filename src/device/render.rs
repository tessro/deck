use ab_glyph::{FontRef, PxScale};
use anyhow::Result;
use image::{DynamicImage, ImageBuffer, Rgb, RgbImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use std::path::Path;

pub struct ButtonRenderer {
    size: (usize, usize),
    font_data: Vec<u8>,
}

impl ButtonRenderer {
    pub fn new(size: (usize, usize)) -> Self {
        // Use embedded font data from system
        let font_data = include_bytes!("/System/Library/Fonts/Helvetica.ttc").to_vec();

        Self { size, font_data }
    }

    pub fn render(
        &self,
        label: Option<&str>,
        icon_path: Option<&str>,
        color: Option<&str>,
    ) -> Result<Vec<u8>> {
        let (width, height) = self.size;
        let mut img: RgbImage = ImageBuffer::new(width as u32, height as u32);

        // Background color
        let bg_color = color
            .and_then(parse_hex_color)
            .unwrap_or(Rgb([30, 30, 30]));

        draw_filled_rect_mut(
            &mut img,
            Rect::at(0, 0).of_size(width as u32, height as u32),
            bg_color,
        );

        // Icon
        if let Some(path) = icon_path {
            let expanded = shellexpand::tilde(path);
            match image::open(Path::new(expanded.as_ref())) {
                Ok(icon) => {
                    let icon = icon.resize(
                        (width as u32 * 3) / 4,
                        (height as u32 * 3) / 4,
                        image::imageops::FilterType::Lanczos3,
                    );
                    let icon_rgb = icon.to_rgb8();
                    let x_offset = (width - icon_rgb.width() as usize) / 2;
                    let y_offset = if label.is_some() {
                        (height - icon_rgb.height() as usize) / 4
                    } else {
                        (height - icon_rgb.height() as usize) / 2
                    };

                    for (x, y, pixel) in icon_rgb.enumerate_pixels() {
                        let tx = x as usize + x_offset;
                        let ty = y as usize + y_offset;
                        if tx < width && ty < height {
                            img.put_pixel(tx as u32, ty as u32, *pixel);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Warning: failed to load icon '{}': {}", path, e);
                }
            }
        }

        // Label
        if let Some(text) = label {
            match FontRef::try_from_slice(&self.font_data) {
                Ok(font) => {
                    let scale = PxScale::from((height as f32) / 4.0);
                    let text_width = self.text_width(text, &font, scale);
                    let x = ((width as i32) - text_width) / 2;
                    let y = if icon_path.is_some() {
                        (height as i32 * 3) / 4
                    } else {
                        (height as i32) / 2 - (scale.y as i32) / 2
                    };

                    draw_text_mut(&mut img, Rgb([255, 255, 255]), x, y, scale, &font, text);
                }
                Err(e) => {
                    eprintln!("Warning: failed to parse font: {}", e);
                }
            }
        }

        // Convert to JPEG
        let mut buf = Vec::new();
        let dyn_img = DynamicImage::ImageRgb8(img);
        dyn_img.write_to(
            &mut std::io::Cursor::new(&mut buf),
            image::ImageFormat::Jpeg,
        )?;

        Ok(buf)
    }

    fn text_width(&self, text: &str, font: &FontRef, scale: PxScale) -> i32 {
        use ab_glyph::{Font, ScaleFont};
        let scaled_font = font.as_scaled(scale);
        text.chars()
            .map(|c| {
                let glyph_id = font.glyph_id(c);
                scaled_font.h_advance(glyph_id).ceil() as i32
            })
            .sum()
    }
}

fn parse_hex_color(hex: &str) -> Option<Rgb<u8>> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Rgb([r, g, b]))
}
