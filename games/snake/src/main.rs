use std::error::Error;

use engine::{Camera, Color, Game, Object, Scene, Shape, WindowConfig};
use glam::{Vec3, vec3};

/// Number of cells along each side of the board.
const BOARD_SIZE: usize = 16;
const TILE_THICKNESS: f32 = 0.2;

const TILE_COLORS: [Color; 2] = [Color::rgb(44, 50, 66), Color::rgb(52, 59, 77)];

fn main() -> Result<(), Box<dyn Error>> {
    let config = WindowConfig {
        title: "Snake".into(),
        width: 1280,
        height: 720,
    };
    engine::run(config, Snake)
}

struct Snake;

impl Game for Snake {
    fn draw(&self, scene: &mut Scene) {
        scene.camera = Camera {
            target: Vec3::ZERO,
            pitch: 60_f32.to_radians(),
            visible_area: vec3(18.0, 4.0, 18.0),
        };
        add_board(scene);
        add_sample_cubes(scene);
    }
}

/// Adds one tile per cell. The top of the board is at a height of zero.
fn add_board(scene: &mut Scene) {
    // Nearest rows first: where two tiles meet, the top of the nearer one must win over the side
    // of the other, which is at the same depth.
    for row in (0..BOARD_SIZE).rev() {
        for column in 0..BOARD_SIZE {
            scene.add(Object {
                shape: Shape::Cube,
                position: cell_center(column, row) - Vec3::Y * TILE_THICKNESS / 2.0,
                size: vec3(1.0, TILE_THICKNESS, 1.0),
                color: TILE_COLORS[(row + column) % 2],
            });
        }
    }
}

/// Adds a few cubes to check sizes, colors and overlaps, until the real game (T-022).
fn add_sample_cubes(scene: &mut Scene) {
    let samples = [
        (2, 3, Vec3::ONE, Color::rgb(232, 90, 64)),
        (7, 8, Vec3::splat(0.5), Color::rgb(96, 200, 96)),
        (8, 8, Vec3::splat(0.8), Color::rgb(140, 230, 130)),
        (12, 4, vec3(1.0, 2.0, 1.0), Color::rgb(90, 140, 230)),
        (12, 3, Vec3::ONE, Color::rgb(230, 200, 80)),
        (4, 12, vec3(3.0, 0.5, 1.0), Color::rgb(190, 110, 210)),
    ];
    for (column, row, size, color) in samples {
        scene.add(Object {
            shape: Shape::Cube,
            position: cell_center(column, row) + Vec3::Y * size.y / 2.0,
            size,
            color,
        });
    }
}

/// Returns the center of a cell, on top of the board. Row 0 is the furthest from the player.
fn cell_center(column: usize, row: usize) -> Vec3 {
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

    #[test]
    fn everything_is_in_the_visible_area() {
        let mut scene = Scene::default();
        Snake.draw(&mut scene);

        let limit = scene.camera.visible_area / 2.0;
        for object in scene.objects() {
            let offset = object.position - scene.camera.target;
            let extent = offset.abs() + object.size / 2.0;
            assert!(extent.cmple(limit).all(), "out of view: {object:?}");
        }
    }
}
