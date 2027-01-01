//! How the game looks.

use engine::{Anchor, Camera, Color, Object, ObjectId, Scene, Shape, Text};
use glam::{Vec2, Vec3, vec2, vec3};

use crate::rules::{BOARD_SIZE, Cell};

const TILE_THICKNESS: f32 = 0.2;

const BORDER_THICKNESS: f32 = 0.5;
/// Low enough not to hide the snake on the nearest row.
const BORDER_HEIGHT: f32 = 0.4;

// Sizes are in cells. The head is large enough to hide the food it eats.
const HEAD_SIZE: f32 = 0.95;
const BODY_SIZE: f32 = 0.8;
const FOOD_SIZE: f32 = 0.5;

const SCORE_COLOR: Color = Color::rgb(255, 255, 255);
const MESSAGE_COLOR: Color = Color::rgb(255, 220, 120);
const CONTROLS_COLOR: Color = Color::rgb(150, 160, 185);

// Text sizes are fractions of the smallest side of the window.
const SCORE_SIZE: f32 = 0.05;
const MESSAGE_SIZE: f32 = 0.15;
/// Small enough for the whole line to fit in a square window.
const CONTROLS_SIZE: f32 = 0.024;

const CONTROLS: &str =
    "Flèches ou ZQSD : diriger  ·  Entrée : jouer  ·  Espace : pause  ·  Échap : quitter";

/// The colors of everything but the texts.
pub struct Palette {
    pub background: Color,
    tiles: [Color; 2],
    border: Color,
    head: Color,
    body: Color,
    food: Color,
}

pub const PALETTE: Palette = palette(100);
/// Makes a message stand out, even above a snake that fills the board.
pub const DARK_PALETTE: Palette = palette(60);

/// Returns the colors of the game, at a percentage of their usual brightness.
const fn palette(brightness: u16) -> Palette {
    const fn scale(component: u8, brightness: u16) -> u8 {
        (component as u16 * brightness / 100) as u8
    }
    const fn color(brightness: u16, red: u8, green: u8, blue: u8) -> Color {
        Color::rgb(
            scale(red, brightness),
            scale(green, brightness),
            scale(blue, brightness),
        )
    }

    Palette {
        background: color(brightness, 22, 25, 34),
        tiles: [color(brightness, 44, 50, 66), color(brightness, 52, 59, 77)],
        border: color(brightness, 112, 124, 155),
        head: color(brightness, 150, 235, 130),
        body: color(brightness, 80, 180, 85),
        food: color(brightness, 240, 95, 50),
    }
}

/// Shows the whole board, seen from the front and above.
pub fn camera() -> Camera {
    Camera {
        target: Vec3::ZERO,
        pitch: 60_f32.to_radians(),
        visible_area: vec3(18.0, 2.0, 18.0),
    }
}

/// Adds one tile per cell. The top of the board is at a height of zero.
pub fn add_board(scene: &mut Scene, palette: &Palette) {
    // Nearest rows first: where two tiles meet, the top of the nearer one must win over the side
    // of the other, which is at the same depth.
    for row in (0..BOARD_SIZE).rev() {
        for column in 0..BOARD_SIZE {
            scene.add(Object {
                id: None,
                shape: Shape::Cube,
                position: board_position(vec2(column as f32, row as f32))
                    - Vec3::Y * TILE_THICKNESS / 2.0,
                size: vec3(1.0, TILE_THICKNESS, 1.0),
                color: palette.tiles[(row + column) % 2],
            });
        }
    }
}

/// Adds a low wall on each side of the board, to show that its edges are deadly.
pub fn add_border(scene: &mut Scene, palette: &Palette) {
    let board = BOARD_SIZE as f32;
    let distance = (board + BORDER_THICKNESS) / 2.0;
    let full_length = board + 2.0 * BORDER_THICKNESS;
    // The walls start below the board, to hide the sides of the tiles.
    let height = BORDER_HEIGHT + TILE_THICKNESS;
    let y = BORDER_HEIGHT - height / 2.0;

    for side in [-1.0, 1.0] {
        // The left and right walls fit between the other two.
        let left_or_right = (
            vec3(side * distance, y, 0.0),
            vec3(BORDER_THICKNESS, height, board),
        );
        let back_or_front = (
            vec3(0.0, y, side * distance),
            vec3(full_length, height, BORDER_THICKNESS),
        );
        for (position, size) in [left_or_right, back_or_front] {
            scene.add(Object {
                id: None,
                shape: Shape::Cube,
                position,
                size,
                color: palette.border,
            });
        }
    }
}

/// Adds the snake, given the identifier and the place of each part, from head to tail.
pub fn add_snake(
    scene: &mut Scene,
    palette: &Palette,
    parts: impl Iterator<Item = (ObjectId, Vec2)>,
) {
    for (index, (id, place)) in parts.enumerate() {
        let (size, color) = if index == 0 {
            (HEAD_SIZE, palette.head)
        } else {
            (BODY_SIZE, palette.body)
        };
        add_cube(scene, Some(id), place, size, color);
    }
}

pub fn add_food(scene: &mut Scene, palette: &Palette, cell: Cell) {
    let place = vec2(cell.column as f32, cell.row as f32);
    // No identifier: food must not glide from one place to the next.
    add_cube(scene, None, place, FOOD_SIZE, palette.food);
}

pub fn add_score(scene: &mut Scene, score: usize) {
    scene.add_text(Text {
        content: format!("Score : {score}"),
        anchor: Anchor::TopLeft,
        offset: vec2(0.03, -0.02),
        size: SCORE_SIZE,
        color: SCORE_COLOR,
    });
}

/// Adds a large text in the middle of the window.
pub fn add_message(scene: &mut Scene, message: &str) {
    scene.add_text(Text {
        content: message.into(),
        anchor: Anchor::Center,
        offset: Vec2::ZERO,
        size: MESSAGE_SIZE,
        color: MESSAGE_COLOR,
    });
}

/// Adds the score of a round that is over, under the message.
pub fn add_final_score(scene: &mut Scene, score: usize) {
    scene.add_text(Text {
        content: format!("Score : {score}"),
        anchor: Anchor::Center,
        offset: vec2(0.0, -0.12),
        size: SCORE_SIZE,
        color: SCORE_COLOR,
    });
}

/// Adds a reminder of the keys, the same at every moment of the game.
pub fn add_controls(scene: &mut Scene) {
    scene.add_text(Text {
        content: CONTROLS.into(),
        anchor: Anchor::Bottom,
        offset: vec2(0.0, 0.01),
        size: CONTROLS_SIZE,
        color: CONTROLS_COLOR,
    });
}

/// Adds a cube resting on the board.
fn add_cube(scene: &mut Scene, id: Option<ObjectId>, place: Vec2, size: f32, color: Color) {
    scene.add(Object {
        id,
        shape: Shape::Cube,
        position: board_position(place) + Vec3::Y * size / 2.0,
        size: Vec3::splat(size),
        color,
    });
}

/// Converts a column and a row to a position on top of the board. Whole numbers are the centers of
/// cells. Row 0 is the furthest from the player.
fn board_position(place: Vec2) -> Vec3 {
    let center = (BOARD_SIZE as f32 - 1.0) / 2.0;
    vec3(place.x - center, 0.0, place.y - center)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_is_centered_and_has_one_tile_per_cell() {
        let mut scene = Scene::default();
        add_board(&mut scene, &PALETTE);

        assert_eq!(scene.objects().len(), 16 * 16);
        let sum: Vec3 = scene.objects().iter().map(|tile| tile.position).sum();
        assert_eq!((sum.x, sum.z), (0.0, 0.0));
    }

    #[test]
    fn border_surrounds_the_board_without_covering_it() {
        let mut scene = Scene::default();
        add_border(&mut scene, &PALETTE);

        let is_covered = |x: f32, z: f32| {
            scene.objects().iter().any(|wall| {
                let distance = (vec3(x, wall.position.y, z) - wall.position).abs();
                distance.cmplt(wall.size / 2.0).all()
            })
        };
        let edge = BOARD_SIZE as f32 / 2.0;
        // Goes along each side, corners included, just outside then just inside the board.
        for step in -80..=80 {
            let along = step as f32 / 10.0;
            for side in [-edge, edge] {
                let (outside, inside) = (side * 1.01, side * 0.99);
                assert!(is_covered(along, outside), "hole at {along}, {outside}");
                assert!(
                    is_covered(outside, along * 0.99),
                    "hole at {outside}, {along}"
                );
                assert!(!is_covered(along * 0.99, inside));
                assert!(!is_covered(inside, along * 0.99));
            }
        }
    }
}
