//! Smooths movement by showing a state between the last two updates.

use std::collections::HashMap;

use glam::FloatExt;

use crate::{
    camera::Camera,
    scene::{Object, ObjectId, Scene},
};

/// The last two scenes described by the game, and the one shown between them.
pub struct SceneHistory {
    previous: Scene,
    current: Scene,
    /// Objects of the previous scene that have an identifier.
    previous_by_id: HashMap<ObjectId, Object>,
    /// Kept from one image to the next to reuse its memory.
    shown: Scene,
}

impl SceneHistory {
    /// Starts with a single scene, in which nothing moves yet.
    pub fn new(first: Scene) -> Self {
        let mut history = Self {
            previous: first.clone(),
            current: first,
            previous_by_id: HashMap::new(),
            shown: Scene::default(),
        };
        history.index_previous();
        history
    }

    /// Records the scene following an update. The game describes it in an empty scene.
    pub fn record(&mut self, describe: impl FnOnce(&mut Scene)) {
        std::mem::swap(&mut self.previous, &mut self.current);
        self.index_previous();

        self.current.clear();
        describe(&mut self.current);
    }

    /// Returns the scene to show, from 0 (the previous one) to 1 (the current one).
    pub fn at(&mut self, interpolation: f32) -> &Scene {
        self.shown.clear();
        self.shown.camera =
            interpolate_camera(&self.previous.camera, &self.current.camera, interpolation);

        self.shown.background = self.current.background;

        for object in self.current.objects() {
            let previous = object.id.and_then(|id| self.previous_by_id.get(&id));
            self.shown.add(match previous {
                Some(previous) => interpolate_object(previous, object, interpolation),
                None => *object,
            });
        }
        for text in self.current.texts() {
            self.shown.add_text(text.clone());
        }
        &self.shown
    }

    fn index_previous(&mut self) {
        self.previous_by_id.clear();
        for object in self.previous.objects() {
            if let Some(id) = object.id {
                let duplicate = self.previous_by_id.insert(id, *object);
                debug_assert!(
                    duplicate.is_none(),
                    "two objects share the identifier {id:?}"
                );
            }
        }
    }
}

fn interpolate_object(from: &Object, to: &Object, interpolation: f32) -> Object {
    Object {
        position: from.position.lerp(to.position, interpolation),
        size: from.size.lerp(to.size, interpolation),
        ..*to
    }
}

fn interpolate_camera(from: &Camera, to: &Camera, interpolation: f32) -> Camera {
    Camera {
        target: from.target.lerp(to.target, interpolation),
        pitch: from.pitch.lerp(to.pitch, interpolation),
        visible_area: from.visible_area.lerp(to.visible_area, interpolation),
    }
}

#[cfg(test)]
mod tests {
    use glam::{Vec2, Vec3};

    use super::*;
    use crate::scene::{Anchor, Color, Shape, Text};

    fn object(id: Option<ObjectId>, x: f32) -> Object {
        Object {
            id,
            shape: Shape::Cube,
            position: Vec3::X * x,
            size: Vec3::ONE,
            color: Color::rgb(0, 0, 0),
        }
    }

    fn scene(objects: &[Object]) -> Scene {
        let mut scene = Scene::default();
        for object in objects {
            scene.add(*object);
        }
        scene
    }

    /// Positions along X shown between two scenes.
    fn shown_between(before: &[Object], after: &[Object], interpolation: f32) -> Vec<f32> {
        let mut history = SceneHistory::new(scene(before));
        history.record(|current| *current = scene(after));
        let shown = history.at(interpolation).objects();
        shown.iter().map(|object| object.position.x).collect()
    }

    #[test]
    fn identified_object_slides_between_its_positions() {
        let id = Some(ObjectId::unique());
        let (before, after) = ([object(id, 2.0)], [object(id, 4.0)]);
        assert_eq!(shown_between(&before, &after, 0.0), [2.0]);
        assert_eq!(shown_between(&before, &after, 0.5), [3.0]);
        assert_eq!(shown_between(&before, &after, 1.0), [4.0]);
    }

    #[test]
    fn size_is_interpolated_but_not_color() {
        let id = Some(ObjectId::unique());
        let mut after = object(id, 0.0);
        after.size = Vec3::splat(3.0);
        after.color = Color::rgb(255, 255, 255);
        let mut history = SceneHistory::new(scene(&[object(id, 0.0)]));
        history.record(|current| current.add(after));

        let shown = history.at(0.5).objects()[0];
        assert_eq!(shown.size, Vec3::splat(2.0));
        assert_eq!(shown.color, after.color);
    }

    #[test]
    fn object_without_identifier_is_shown_as_is() {
        let (before, after) = ([object(None, 2.0)], [object(None, 4.0)]);
        assert_eq!(shown_between(&before, &after, 0.5), [4.0]);
    }

    #[test]
    fn objects_can_appear_disappear_and_change_order() {
        let first = Some(ObjectId::unique());
        let second = Some(ObjectId::unique());
        let third = Some(ObjectId::unique());
        let before = [object(first, 0.0), object(second, 10.0)];
        let after = [object(third, 50.0), object(second, 20.0)];
        // The third appears in place, the second slides, and the first is gone.
        assert_eq!(shown_between(&before, &after, 0.5), [50.0, 15.0]);
    }

    #[test]
    fn background_is_the_current_one() {
        let background = Color::rgb(10, 20, 30);
        let mut history = SceneHistory::new(Scene::default());
        history.record(|current| current.background = background);
        assert_eq!(history.at(0.5).background, background);
    }

    #[test]
    fn texts_are_the_current_ones() {
        let text = |content: &str| Text {
            content: content.into(),
            anchor: Anchor::Top,
            offset: Vec2::ZERO,
            size: 0.1,
            color: Color::rgb(0, 0, 0),
        };
        let mut history = SceneHistory::new(Scene::default());
        history.record(|current| current.add_text(text("12")));
        history.record(|current| current.add_text(text("13")));
        assert_eq!(history.at(0.5).texts(), [text("13")]);
    }

    #[test]
    fn camera_is_interpolated() {
        let mut history = SceneHistory::new(Scene::default());
        history.record(|current| current.camera.target = Vec3::X * 4.0);
        assert_eq!(history.at(0.25).camera.target, Vec3::X);
    }

    #[test]
    fn object_that_stops_moving_stays_in_place() {
        let id = Some(ObjectId::unique());
        let mut history = SceneHistory::new(scene(&[object(id, 2.0)]));
        history.record(|current| current.add(object(id, 4.0)));
        history.record(|current| current.add(object(id, 4.0)));
        assert_eq!(history.at(0.5).objects()[0].position.x, 4.0);
    }

    #[test]
    #[should_panic(expected = "share the identifier")]
    #[cfg(debug_assertions)]
    fn duplicate_identifiers_are_reported() {
        let id = Some(ObjectId::unique());
        SceneHistory::new(scene(&[object(id, 0.0), object(id, 5.0)]));
    }
}
