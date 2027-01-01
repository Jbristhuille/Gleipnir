//! How the game looks.

use engine::{Color, Object, Scene, Shape};
use glam::{Vec3, vec3};

use crate::rules::BOARD_SIZE;

const TILE_THICKNESS: f32 = 0.2;

const TILE_COLORS: [Color; 2] = [Color::rgb(44, 50, 66), Color::rgb(52, 59, 77)];

/// Adds one tile per cell. The top of the board is at a height of zero.
pub fn add_board(scene: &mut Scene) {
    // Nearest rows first: where two tiles meet, the top of the nearer one must win over the side
    // of the other, which is at the same depth.
    for row in (0..BOARD_SIZE).rev() {
        for column in 0..BOARD_SIZE {
            scene.add(Object {
                id: None,
                shape: Shape::Cube,
                position: cell_center(column, row) - Vec3::Y * TILE_THICKNESS / 2.0,
                size: vec3(1.0, TILE_THICKNESS, 1.0),
                color: TILE_COLORS[(row + column) % 2],
            });
        }
    }
}

/// Returns the center of a cell, on top of the board. Row 0 is the furthest from the player.
pub fn cell_center(column: usize, row: usize) -> Vec3 {
    let offset = (BOARD_SIZE as f32 - 1.0) / 2.0;
    vec3(column as f32 - offset, 0.0, row as f32 - offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_is_centered_and_has_one_tile_per_cell() {
        let mut scene = Scene::default();
        add_board(&mut scene);

        assert_eq!(scene.objects().len(), 16 * 16);
        let sum: Vec3 = scene.objects().iter().map(|tile| tile.position).sum();
        assert_eq!((sum.x, sum.z), (0.0, 0.0));
    }
}
