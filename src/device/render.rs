use anyhow::Result;
use core_foundation::attributed_string::CFMutableAttributedString;
use core_foundation::base::TCFType;
use core_foundation::string::CFString;
use core_graphics::base::CGFloat;
use core_graphics::color::CGColor;
use core_graphics::color_space::CGColorSpace;
use core_graphics::context::CGContext;
use core_graphics::geometry::{CGPoint, CGRect, CGSize};
use core_text::font::new_from_name;
use core_text::line::CTLine;
use core_text::string_attributes::{kCTFontAttributeName, kCTForegroundColorAttributeName};
use image::{DynamicImage, ImageBuffer, Rgb, RgbImage};
use imageproc::drawing::draw_filled_rect_mut;
use imageproc::rect::Rect;
use std::path::Path;

pub struct ButtonRenderer {
    size: (usize, usize),
}

impl ButtonRenderer {
    pub fn new(size: (usize, usize)) -> Self {
        Self { size }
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

        // Label using Core Text
        if let Some(text) = label {
            self.draw_label_core_text(&mut img, text, icon_path.is_some(), bg_color);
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

    fn draw_label_core_text(
        &self,
        img: &mut RgbImage,
        text: &str,
        has_icon: bool,
        bg_color: Rgb<u8>,
    ) {
        let (width, height) = self.size;
        let base_font_size = (height as CGFloat) / 4.0;
        let font_size = if is_emoji_only(text) {
            base_font_size * 2.0
        } else {
            base_font_size
        };

        // Try JetBrains Mono first, fall back to Menlo, then Helvetica
        let font = new_from_name("JetBrainsMono-Regular", font_size)
            .or_else(|_| new_from_name("Menlo", font_size))
            .or_else(|_| new_from_name("Helvetica", font_size))
            .expect("Failed to load any font");

        // Create attributed string
        let cf_string = CFString::new(text);
        let mut attr_string = CFMutableAttributedString::new();
        let range = core_foundation::base::CFRange::init(0, 0);
        attr_string.replace_str(&cf_string, range);

        let full_range = core_foundation::base::CFRange::init(0, attr_string.char_len());

        // Set font attribute
        unsafe {
            attr_string.set_attribute(full_range, kCTFontAttributeName, &font);
        }

        // Set white foreground color
        let white_color = CGColor::rgb(1.0, 1.0, 1.0, 1.0);
        unsafe {
            attr_string.set_attribute(full_range, kCTForegroundColorAttributeName, &white_color);
        }

        // Create line
        let line = CTLine::new_with_attributed_string(attr_string.as_concrete_TypeRef());

        // Get text bounds
        let text_bounds = line.get_typographic_bounds();
        let text_width = text_bounds.width;
        let ascent = text_bounds.ascent;
        let descent = text_bounds.descent;
        let text_height = ascent + descent;

        // Calculate X position (centered horizontally)
        let x = ((width as CGFloat) - text_width) / 2.0;

        // Create a bitmap context for rendering
        let color_space = CGColorSpace::create_device_rgb();
        let mut ctx = CGContext::create_bitmap_context(
            None,
            width,
            height,
            8,
            width * 4,
            &color_space,
            core_graphics::base::kCGImageAlphaPremultipliedLast,
        );

        // Fill background
        ctx.set_rgb_fill_color(
            bg_color[0] as CGFloat / 255.0,
            bg_color[1] as CGFloat / 255.0,
            bg_color[2] as CGFloat / 255.0,
            1.0,
        );
        ctx.fill_rect(CGRect::new(
            &CGPoint::new(0.0, 0.0),
            &CGSize::new(width as CGFloat, height as CGFloat),
        ));

        // Calculate Y position for text baseline
        // CG origin is bottom-left, but bitmap may be stored top-down
        let y = if has_icon {
            (height as CGFloat * 3.0) / 4.0 - descent
        } else {
            (height as CGFloat + text_height) / 2.0 - ascent
        };

        // Keep the default text matrix; bitmap contexts use a y-up coordinate system.
        ctx.set_text_matrix(&core_graphics::geometry::CG_AFFINE_TRANSFORM_IDENTITY);
        ctx.set_text_position(x, y);
        line.draw(&ctx);

        // Extract pixels from context
        let pixels = ctx.data();

        // Copy pixels to image (RGBA -> RGB)
        for py in 0..height {
            for px in 0..width {
                let src_idx = (py * width + px) * 4;
                let r = pixels[src_idx];
                let g = pixels[src_idx + 1];
                let b = pixels[src_idx + 2];
                let a = pixels[src_idx + 3];

                // Only copy non-background pixels (where text was drawn)
                if a > 0 {
                    // Alpha blend with existing image
                    let alpha = a as f32 / 255.0;
                    let existing = img.get_pixel(px as u32, py as u32);
                    let blend = |old: u8, new: u8| -> u8 {
                        ((old as f32 * (1.0 - alpha)) + (new as f32 * alpha)) as u8
                    };
                    img.put_pixel(
                        px as u32,
                        py as u32,
                        Rgb([
                            blend(existing[0], r),
                            blend(existing[1], g),
                            blend(existing[2], b),
                        ]),
                    );
                }
            }
        }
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

fn is_emoji_only(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    // Check if string contains only emoji characters
    // This covers most common emoji ranges including symbols, pictographs, and emoticons
    s.chars().all(|c| {
        matches!(c,
            '\u{1F600}'..='\u{1F64F}' | // Emoticons
            '\u{1F300}'..='\u{1F5FF}' | // Misc Symbols and Pictographs
            '\u{1F680}'..='\u{1F6FF}' | // Transport and Map
            '\u{1F700}'..='\u{1F77F}' | // Alchemical Symbols
            '\u{1F780}'..='\u{1F7FF}' | // Geometric Shapes Extended
            '\u{1F800}'..='\u{1F8FF}' | // Supplemental Arrows-C
            '\u{1F900}'..='\u{1F9FF}' | // Supplemental Symbols and Pictographs
            '\u{1FA00}'..='\u{1FA6F}' | // Chess Symbols
            '\u{1FA70}'..='\u{1FAFF}' | // Symbols and Pictographs Extended-A
            '\u{2600}'..='\u{26FF}'   | // Misc symbols (sun, moon, stars, etc)
            '\u{2700}'..='\u{27BF}'   | // Dingbats
            '\u{2B00}'..='\u{2BFF}'   | // Misc Symbols and Arrows (⬅️, ⬆️, etc)
            '\u{FE00}'..='\u{FE0F}'   | // Variation Selectors (emoji modifiers)
            '\u{200D}'                  // Zero Width Joiner (for combined emoji)
        )
    })
}
