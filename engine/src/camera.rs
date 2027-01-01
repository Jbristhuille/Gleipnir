//! Where the scene is seen from.

use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx::orthographic, view::look_at_mat4},
};

/// Distance from the camera to its target. It does not change the size of objects, as the
/// projection is orthographic, but anything further than this from the target may be cut off.
const DISTANCE: f32 = 100.0;

/// An orthographic camera facing the scene, tilted downwards.
pub struct Camera {
    /// The point shown at the center of the window.
    pub target: Vec3,
    /// Angle above the horizon, in radians: 0 looks straight ahead, a quarter turn straight down.
    pub pitch: f32,
    /// Height of the visible area, in world units. Its width follows the window proportions.
    pub visible_height: f32,
}

impl Camera {
    /// Returns the matrix turning world positions into screen positions.
    ///
    /// The aspect ratio is the window width divided by its height.
    pub fn view_projection(&self, aspect_ratio: f32) -> Mat4 {
        let (sin, cos) = self.pitch.sin_cos();
        let towards_camera = Vec3::new(0.0, sin, cos);
        // Perpendicular to the line of sight, so that looking straight down works too.
        let up = Vec3::new(0.0, cos, -sin);

        let eye = self.target + towards_camera * DISTANCE;
        let view = look_at_mat4(eye, self.target, up);

        let top = self.visible_height / 2.0;
        let right = top * aspect_ratio;
        let projection = orthographic(-right, right, -top, top, 0.0, 2.0 * DISTANCE);

        projection * view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: Vec3 = Vec3::new(3.0, -2.0, 5.0);
    const VISIBLE_HEIGHT: f32 = 4.0;

    /// Position on screen, in world units from the center, of a point given relative to the
    /// target. X goes right, Y goes up, and Z is the depth, from 0 (near) to 1 (far).
    fn project(offset: Vec3, aspect_ratio: f32) -> Vec3 {
        let camera = Camera {
            target: TARGET,
            pitch: 60_f32.to_radians(),
            visible_height: VISIBLE_HEIGHT,
        };
        let screen = camera
            .view_projection(aspect_ratio)
            .project_point3(TARGET + offset);
        let half_height = VISIBLE_HEIGHT / 2.0;
        screen * Vec3::new(half_height * aspect_ratio, half_height, 1.0)
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-4,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn target_is_at_the_center() {
        let center = project(Vec3::ZERO, 1.5);
        assert_near(center.x, 0.0);
        assert_near(center.y, 0.0);
    }

    #[test]
    fn axes_point_in_the_documented_directions() {
        assert!(project(Vec3::X, 1.0).x > 0.0);
        assert!(project(Vec3::Y, 1.0).y > 0.0);
        // Away from the player is up on the screen, as seen from above.
        assert!(project(Vec3::NEG_Z, 1.0).y > 0.0);
    }

    #[test]
    fn pitch_is_the_angle_above_the_horizon() {
        let pitch = 60_f32.to_radians();
        assert_near(project(Vec3::Y, 1.0).y, pitch.cos());
        assert_near(project(Vec3::NEG_Z, 1.0).y, pitch.sin());
    }

    #[test]
    fn window_proportions_do_not_distort_the_image() {
        for aspect_ratio in [0.3, 1.0, 16.0 / 9.0, 4.0] {
            assert_near(project(Vec3::X, aspect_ratio).x, 1.0);
            assert_near(project(Vec3::Y, aspect_ratio).y, 60_f32.to_radians().cos());
        }
    }

    #[test]
    fn closer_points_have_a_smaller_depth() {
        let center = project(Vec3::ZERO, 1.0).z;
        assert!(project(Vec3::Y, 1.0).z < center);
        assert!(project(Vec3::Z, 1.0).z < center);
        assert!(project(Vec3::NEG_Z, 1.0).z > center);
        assert!((0.0..=1.0).contains(&center));
    }
}
