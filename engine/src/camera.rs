//! Where the scene is seen from.

use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx::orthographic, view::look_at_mat4},
};

/// Distance from the camera to its target. It does not change the size of objects, as the
/// projection is orthographic, but anything further than this from the target may be cut off.
const DISTANCE: f32 = 100.0;

/// An orthographic camera facing the scene, tilted downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The point shown at the center of the window.
    pub target: Vec3,
    /// Angle above the horizon, in radians: 0 looks straight ahead, a quarter turn straight down.
    pub pitch: f32,
    /// Size of a box centered on the target, which always stays entirely visible. Margins appear
    /// around it when the window has different proportions.
    pub visible_area: Vec3,
}

impl Default for Camera {
    /// Looks straight ahead at a small area around the origin.
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            pitch: 0.0,
            visible_area: Vec3::splat(10.0),
        }
    }
}

impl Camera {
    /// Returns the matrix turning world positions into screen positions.
    ///
    /// The aspect ratio is the window width divided by its height.
    pub(crate) fn view_projection(&self, aspect_ratio: f32) -> Mat4 {
        let (sin, cos) = self.pitch.sin_cos();
        let towards_camera = Vec3::new(0.0, sin, cos);
        // Perpendicular to the line of sight, so that looking straight down works too.
        let up = Vec3::new(0.0, cos, -sin);

        let eye = self.target + towards_camera * DISTANCE;
        let view = look_at_mat4(eye, self.target, up);

        let top = self.visible_height(aspect_ratio) / 2.0;
        let right = top * aspect_ratio;
        let projection = orthographic(-right, right, -top, top, 0.0, 2.0 * DISTANCE);

        projection * view
    }

    /// Returns the height shown by the window, in world units, so that the visible area fits.
    fn visible_height(&self, aspect_ratio: f32) -> f32 {
        let (sin, cos) = self.pitch.sin_cos();
        let area = self.visible_area;

        // From above, the height of the box looks shorter, and its depth takes up some height.
        let area_height = area.y * cos + area.z * sin;
        let height_showing_full_width = area.x / aspect_ratio;
        area_height.max(height_showing_full_width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERA: Camera = Camera {
        target: Vec3::new(3.0, -2.0, 5.0),
        pitch: PITCH,
        visible_area: Vec3::new(8.0, 1.0, 6.0),
    };
    /// 60 degrees.
    const PITCH: f32 = std::f32::consts::FRAC_PI_3;
    /// Tall, square, usual and very wide windows.
    const ASPECT_RATIOS: [f32; 4] = [0.3, 1.0, 16.0 / 9.0, 4.0];

    /// Position in the window of a point given relative to the target. X goes right and Y goes
    /// up, from -1 to 1, and Z is the depth, from 0 (near) to 1 (far).
    fn project(offset: Vec3, aspect_ratio: f32) -> Vec3 {
        CAMERA
            .view_projection(aspect_ratio)
            .project_point3(CAMERA.target + offset)
    }

    /// Same as `project`, with X and Y in world units.
    fn project_to_units(offset: Vec3, aspect_ratio: f32) -> Vec3 {
        let half_height = CAMERA.visible_height(aspect_ratio) / 2.0;
        project(offset, aspect_ratio) * Vec3::new(half_height * aspect_ratio, half_height, 1.0)
    }

    /// How far the visible area extends from the center of the window, where 1 is the edge.
    fn visible_area_extent(aspect_ratio: f32) -> Vec3 {
        let mut extent = Vec3::ZERO;
        for x in [-0.5, 0.5] {
            for y in [-0.5, 0.5] {
                for z in [-0.5, 0.5] {
                    let corner = CAMERA.visible_area * Vec3::new(x, y, z);
                    extent = extent.max(project(corner, aspect_ratio).abs());
                }
            }
        }
        extent
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-4,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn target_is_at_the_center() {
        for aspect_ratio in ASPECT_RATIOS {
            let center = project(Vec3::ZERO, aspect_ratio);
            assert_near(center.x, 0.0);
            assert_near(center.y, 0.0);
        }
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
        assert_near(project_to_units(Vec3::Y, 1.0).y, PITCH.cos());
        assert_near(project_to_units(Vec3::NEG_Z, 1.0).y, PITCH.sin());
    }

    #[test]
    fn window_proportions_do_not_distort_the_image() {
        for aspect_ratio in ASPECT_RATIOS {
            assert_near(project_to_units(Vec3::X, aspect_ratio).x, 1.0);
            assert_near(project_to_units(Vec3::Y, aspect_ratio).y, PITCH.cos());
        }
    }

    #[test]
    fn visible_area_fits_without_useless_margins() {
        for aspect_ratio in ASPECT_RATIOS {
            let extent = visible_area_extent(aspect_ratio);
            // The largest dimension touches the edges, so the other one is inside.
            assert_near(extent.x.max(extent.y), 1.0);
        }
    }

    #[test]
    fn margins_are_on_the_sides_of_a_wide_window_and_above_in_a_tall_one() {
        assert!(visible_area_extent(4.0).x < 1.0);
        assert!(visible_area_extent(0.3).y < 1.0);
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
