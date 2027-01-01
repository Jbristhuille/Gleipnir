//! Font, and placement of the letters of a text in the window.

use std::error::Error;

use fontdue::{FontSettings, Metrics};
use glam::{IVec2, UVec2, Vec2, ivec2, vec2};

use crate::scene::{Anchor, Text};

const FONT_FILE: &[u8] = include_bytes!("../assets/fonts/rubik/Rubik-Medium.ttf");

/// The image of a character at a given size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Glyph {
    pub character: char,
    /// Font size, in pixels.
    pub size: u32,
}

/// A glyph to show in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedGlyph {
    pub glyph: Glyph,
    /// Its top left corner, in pixels from the one of the window. Y goes down, as in images.
    pub position: IVec2,
}

/// The font used for all texts.
pub struct Font(fontdue::Font);

impl Font {
    pub fn load() -> Result<Self, Box<dyn Error>> {
        let font = fontdue::Font::from_bytes(FONT_FILE, FontSettings::default())
            .map_err(|error| format!("the font could not be read ({error})"))?;
        Ok(Self(font))
    }

    /// Returns the size of a glyph and how much of each pixel it covers, from 0 to 255, row by row
    /// from the top.
    pub fn rasterize(&self, glyph: Glyph) -> (UVec2, Vec<u8>) {
        let (metrics, coverage) = self.0.rasterize(glyph.character, glyph.size as f32);
        (image_size(&metrics), coverage)
    }

    /// Places each visible glyph of a text, in a window whose size is in pixels.
    pub fn place(&self, text: &Text, window_size: UVec2) -> Vec<PlacedGlyph> {
        let unit = window_size.min_element() as f32;
        // Whole sizes and positions keep the letters sharp.
        let size = (text.size * unit).round() as u32;
        let Some(line) = self.0.horizontal_line_metrics(size as f32) else {
            return Vec::new();
        };

        // Distances from the left of the text to each letter, then to its end.
        let mut width = 0.0;
        let mut letters = Vec::new();
        for character in text.content.chars() {
            let metrics = self.0.metrics(character, size as f32);
            letters.push((character, metrics, width));
            width += metrics.advance_width;
        }

        let text_size = vec2(width, line.ascent - line.descent);
        let free_space = window_size.as_vec2() - text_size;
        let offset = text.offset * vec2(1.0, -1.0) * unit;
        let top_left = free_space * anchor_fractions(text.anchor) + offset;
        let baseline = (top_left.y + line.ascent).round() as i32;

        letters
            .into_iter()
            // Spaces have no image.
            .filter(|(_, metrics, _)| image_size(metrics).min_element() > 0)
            .map(|(character, metrics, distance)| PlacedGlyph {
                glyph: Glyph { character, size },
                position: ivec2(
                    (top_left.x + distance).round() as i32 + metrics.xmin,
                    baseline - metrics.ymin - metrics.height as i32,
                ),
            })
            .collect()
    }
}

fn image_size(metrics: &Metrics) -> UVec2 {
    UVec2::new(metrics.width as u32, metrics.height as u32)
}

/// Returns how much of the free space is left of the text, and above it.
fn anchor_fractions(anchor: Anchor) -> Vec2 {
    match anchor {
        Anchor::TopLeft => vec2(0.0, 0.0),
        Anchor::Top => vec2(0.5, 0.0),
        Anchor::TopRight => vec2(1.0, 0.0),
        Anchor::Left => vec2(0.0, 0.5),
        Anchor::Center => vec2(0.5, 0.5),
        Anchor::Right => vec2(1.0, 0.5),
        Anchor::BottomLeft => vec2(0.0, 1.0),
        Anchor::Bottom => vec2(0.5, 1.0),
        Anchor::BottomRight => vec2(1.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Color;

    /// Wide, square and tall windows.
    const WINDOW_SIZES: [UVec2; 3] = [
        UVec2::new(1280, 720),
        UVec2::new(600, 600),
        UVec2::new(400, 900),
    ];

    fn font() -> Font {
        Font::load().unwrap()
    }

    fn text(content: &str, anchor: Anchor) -> Text {
        Text {
            content: content.into(),
            anchor,
            offset: Vec2::ZERO,
            size: 0.1,
            color: Color::rgb(255, 255, 255),
        }
    }

    /// Top left and bottom right corners of the visible part of a text.
    fn bounds(text: &Text, window_size: UVec2) -> (IVec2, IVec2) {
        let font = font();
        let glyphs = font.place(text, window_size);
        assert!(!glyphs.is_empty());
        glyphs
            .iter()
            .map(|placed| {
                let (size, _) = font.rasterize(placed.glyph);
                (placed.position, placed.position + size.as_ivec2())
            })
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .unwrap()
    }

    #[test]
    fn font_has_french_characters() {
        for character in "ÀÂÇÉÈÊËÎÏÔŒÙÛÜàâçéèêëîïôœùûü’«»—–·…0123456789".chars()
        {
            assert!(font().0.has_glyph(character), "{character} is missing");
        }
    }

    #[test]
    fn text_stays_near_its_anchor() {
        for window_size in WINDOW_SIZES {
            let window = window_size.as_ivec2();
            // Room left around the letters for accents and spacing.
            let margin = window.min_element() / 20;

            let (min, max) = bounds(&text("GAGNÉ", Anchor::TopLeft), window_size);
            assert!(min.cmpge(IVec2::ZERO).all() && min.cmple(IVec2::splat(margin)).all());
            assert!(max.cmplt(window).all());

            let (min, max) = bounds(&text("GAGNÉ", Anchor::BottomRight), window_size);
            assert!(max.cmple(window).all() && max.cmpge(window - margin).all());
            assert!(min.cmpgt(IVec2::ZERO).all());

            let (min, max) = bounds(&text("PAUSE", Anchor::Center), window_size);
            let distance = ((min + max) / 2 - window / 2).abs();
            assert!(distance.cmple(IVec2::splat(margin / 4)).all());
        }
    }

    #[test]
    fn offset_goes_right_and_up() {
        let window_size = UVec2::new(1000, 500);
        let mut moved = text("A", Anchor::Center);
        let (before, _) = bounds(&moved, window_size);
        moved.offset = vec2(0.1, 0.2);
        let (after, _) = bounds(&moved, window_size);
        assert_eq!(after - before, ivec2(50, -100));
    }

    #[test]
    fn size_follows_the_smallest_side_of_the_window() {
        for window_size in [UVec2::new(1280, 500), UVec2::new(500, 1280)] {
            let glyphs = font().place(&text("A", Anchor::Center), window_size);
            assert_eq!(glyphs[0].glyph.size, 50);
        }
    }

    #[test]
    fn spaces_separate_letters_without_being_drawn() {
        let window_size = WINDOW_SIZES[0];
        let position_of_b = |content| {
            let glyphs = font().place(&text(content, Anchor::Left), window_size);
            assert_eq!(glyphs.len(), 2);
            glyphs[1].position.x
        };
        assert!(position_of_b("A B") > position_of_b("AB"));
    }

    #[test]
    fn empty_or_tiny_texts_show_nothing() {
        let window_size = WINDOW_SIZES[0];
        assert!(font().place(&text("", Anchor::Top), window_size).is_empty());
        let mut tiny = text("A", Anchor::Top);
        tiny.size = 0.0;
        assert!(font().place(&tiny, window_size).is_empty());
    }
}
