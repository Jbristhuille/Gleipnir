//! Gathers the images of letters in a single larger one.

use std::collections::HashMap;

use glam::{UVec2, uvec2};

use crate::text::Glyph;

/// Empty space kept between two glyphs.
const GAP: u32 = 1;

/// Where a glyph is in the atlas, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub position: UVec2,
    pub size: UVec2,
}

/// A square image filled row by row, from left to right. Each glyph is stored only once.
pub struct GlyphAtlas {
    side: u32,
    /// How much of each pixel is covered, from 0 to 255.
    pixels: Vec<u8>,
    regions: HashMap<Glyph, Region>,
    /// Where the next glyph goes, if the current row has enough room.
    next: UVec2,
    /// Height of the tallest glyph of the current row.
    row_height: u32,
}

impl GlyphAtlas {
    pub fn new(side: u32) -> Self {
        Self {
            side,
            pixels: vec![0; (side * side) as usize],
            regions: HashMap::new(),
            next: UVec2::ZERO,
            row_height: 0,
        }
    }

    pub fn side(&self) -> u32 {
        self.side
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    pub fn get(&self, glyph: Glyph) -> Option<Region> {
        self.regions.get(&glyph).copied()
    }

    /// Adds the image of a glyph. Returns nothing if there is not enough room left.
    pub fn insert(&mut self, glyph: Glyph, size: UVec2, coverage: &[u8]) -> Option<Region> {
        let mut position = self.next;
        let mut row_height = self.row_height;
        if position.x + size.x > self.side {
            position = uvec2(0, position.y + row_height + GAP);
            row_height = 0;
        }
        if (position + size).max_element() > self.side {
            return None;
        }

        for (row, line) in coverage.chunks_exact(size.x as usize).enumerate() {
            let start = ((position.y + row as u32) * self.side + position.x) as usize;
            self.pixels[start..start + line.len()].copy_from_slice(line);
        }
        self.next = uvec2(position.x + size.x + GAP, position.y);
        self.row_height = row_height.max(size.y);

        let region = Region { position, size };
        self.regions.insert(glyph, region);
        Some(region)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glyph(index: u32) -> Glyph {
        Glyph {
            character: char::from_u32('A' as u32 + index).unwrap(),
            size: 10,
        }
    }

    /// Adds glyphs of various sizes until the atlas is full. Each one is filled with its number.
    fn fill(atlas: &mut GlyphAtlas) -> Vec<Region> {
        let mut regions = Vec::new();
        for index in 0.. {
            let size = uvec2(5 + index % 4, 7 + index % 3);
            let coverage = vec![index as u8 + 1; (size.x * size.y) as usize];
            match atlas.insert(glyph(index), size, &coverage) {
                Some(region) => regions.push(region),
                None => break,
            }
        }
        regions
    }

    #[test]
    fn glyphs_keep_their_pixels() {
        let mut atlas = GlyphAtlas::new(64);
        let regions = fill(&mut atlas);
        assert!(regions.len() > 20, "only {} glyphs fit", regions.len());

        for (index, region) in regions.iter().enumerate() {
            assert_eq!(atlas.get(glyph(index as u32)), Some(*region));
            for y in region.position.y..region.position.y + region.size.y {
                for x in region.position.x..region.position.x + region.size.x {
                    let pixel = atlas.pixels()[(y * atlas.side() + x) as usize];
                    assert_eq!(pixel, index as u8 + 1, "glyph {index} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn glyph_larger_than_the_atlas_is_refused() {
        let mut atlas = GlyphAtlas::new(8);
        assert_eq!(atlas.insert(glyph(0), uvec2(9, 1), &[0; 9]), None);
        assert_eq!(atlas.insert(glyph(0), uvec2(1, 9), &[0; 9]), None);
        assert!(atlas.is_empty());
        // The refusals did not take up any room.
        assert!(atlas.insert(glyph(0), uvec2(8, 8), &[0; 64]).is_some());
    }
}
