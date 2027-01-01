//! What a game wants to show.

use std::sync::atomic::{AtomicU64, Ordering};

use glam::{Vec2, Vec3};

use crate::camera::Camera;

/// Everything visible at a given time. The game describes it again after each update.
#[derive(Clone, Default)]
pub struct Scene {
    pub camera: Camera,
    /// Color of what no object covers. Black by default.
    pub background: Color,
    objects: Vec<Object>,
    texts: Vec<Text>,
}

impl Scene {
    pub fn add(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    /// Adds a text above all the objects, and above the texts already added.
    pub fn add_text(&mut self, text: Text) {
        self.texts.push(text);
    }

    pub fn texts(&self) -> &[Text] {
        &self.texts
    }

    /// Empties the scene, but keeps its memory for the next one.
    pub(crate) fn clear(&mut self) {
        self.camera = Camera::default();
        self.background = Color::default();
        self.objects.clear();
        self.texts.clear();
    }
}

/// Recognizes an object from one update to the next.
///
/// Create it along with what it identifies and keep it there. An identifier created while drawing
/// would be different each time, and nothing would slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    /// Returns an identifier that has never been used since the program started.
    pub fn unique() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
    /// Lets a moving object slide from one update to the next, instead of jumping. Not needed for
    /// what stays still.
    pub id: Option<ObjectId>,
    pub shape: Shape,
    /// Where its center is.
    pub position: Vec3,
    /// Its full size along each axis.
    pub size: Vec3,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Cube,
}

/// A single line of text, placed relative to the window.
///
/// Sizes and distances are fractions of the smallest side of the window: 0.1 is a tenth of it. The
/// text thus grows with the window, and a line that fits in a square window fits in all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub content: String,
    /// The point of the window the text is attached to, by the same point of the text.
    pub anchor: Anchor,
    /// Moves the text away from its anchor. X goes right and Y goes up.
    pub offset: Vec2,
    /// The font size. A line takes up a little more height, to make room for accents.
    pub size: f32,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

/// A color as written in drawing software (sRGB), from 0 to 255 for each component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl Color {
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Converts to amounts of light, from 0 to 1, which shaders can add and multiply.
    pub(crate) fn to_linear(self) -> Vec3 {
        let convert = |component: u8| {
            let value = f32::from(component) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        Vec3::new(convert(self.red), convert(self.green), convert(self.blue))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn colors_are_converted_to_linear() {
        assert_eq!(Color::rgb(0, 0, 0).to_linear(), Vec3::ZERO);
        assert!(
            Color::rgb(255, 255, 255)
                .to_linear()
                .abs_diff_eq(Vec3::ONE, 1e-6)
        );
        // Reference values of the sRGB standard: a middle gray is about a fifth of the light.
        let expected = Vec3::new(0.2159, 0.0030, 0.6038);
        let actual = Color::rgb(128, 10, 204).to_linear();
        assert!(actual.abs_diff_eq(expected, 1e-3), "got {actual}");
    }

    #[test]
    fn identifiers_are_all_different() {
        let ids: HashSet<ObjectId> = (0..1000).map(|_| ObjectId::unique()).collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn clearing_resets_everything() {
        let mut scene = Scene::default();
        scene.camera.target = Vec3::X;
        scene.background = Color::rgb(1, 2, 3);
        scene.add(Object {
            id: None,
            shape: Shape::Cube,
            position: Vec3::ZERO,
            size: Vec3::ONE,
            color: Color::rgb(0, 0, 0),
        });
        scene.add_text(Text {
            content: "text".into(),
            anchor: Anchor::Center,
            offset: Vec2::ZERO,
            size: 0.1,
            color: Color::rgb(0, 0, 0),
        });

        scene.clear();

        assert!(scene.objects().is_empty());
        assert!(scene.texts().is_empty());
        assert_eq!(scene.camera, Camera::default());
        assert_eq!(scene.background, Color::default());
    }
}
