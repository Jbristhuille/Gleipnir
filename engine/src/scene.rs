//! What a game wants to show.

use glam::Vec3;

use crate::camera::Camera;

/// Everything visible in an image. The game fills it again for each image.
#[derive(Default)]
pub struct Scene {
    pub camera: Camera,
    objects: Vec<Object>,
}

impl Scene {
    pub fn add(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    /// Empties the scene, but keeps its memory for the next image.
    pub(crate) fn clear(&mut self) {
        self.camera = Camera::default();
        self.objects.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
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

/// A color as written in drawing software (sRGB), from 0 to 255 for each component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    fn clearing_removes_objects_and_resets_the_camera() {
        let mut scene = Scene::default();
        scene.camera.target = Vec3::X;
        scene.add(Object {
            shape: Shape::Cube,
            position: Vec3::ZERO,
            size: Vec3::ONE,
            color: Color::rgb(0, 0, 0),
        });

        scene.clear();

        assert!(scene.objects().is_empty());
        assert_eq!(scene.camera, Camera::default());
    }
}
