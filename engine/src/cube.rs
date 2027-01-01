//! The cube geometry.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// A corner of a triangle, laid out as the shader expects it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,
    /// How bright the face is, from 0 to 1. Makes faces distinct until there is lighting (T-024).
    pub shade: f32,
}

struct Face {
    /// Direction the face looks at.
    normal: Vec3,
    /// Direction of its top edge.
    up: Vec3,
    shade: f32,
}

const FACES: [Face; 6] = [
    Face {
        normal: Vec3::Z,
        up: Vec3::Y,
        shade: 0.5,
    },
    Face {
        normal: Vec3::NEG_Z,
        up: Vec3::Y,
        shade: 0.5,
    },
    Face {
        normal: Vec3::Y,
        up: Vec3::NEG_Z,
        shade: 1.0,
    },
    Face {
        normal: Vec3::NEG_Y,
        up: Vec3::Z,
        shade: 0.3,
    },
    Face {
        normal: Vec3::X,
        up: Vec3::Y,
        shade: 0.35,
    },
    Face {
        normal: Vec3::NEG_X,
        up: Vec3::Y,
        shade: 0.35,
    },
];

/// Returns the triangles of a cube with sides of one unit, centered on the origin.
///
/// Every three vertices form a triangle, counterclockwise when seen from outside.
pub fn vertices() -> Vec<Vertex> {
    FACES.iter().flat_map(face_vertices).collect()
}

/// Returns the two triangles of a face.
fn face_vertices(face: &Face) -> [Vertex; 6] {
    let right = face.up.cross(face.normal);
    let corner = |x: f32, y: f32| Vertex {
        position: (face.normal + right * x + face.up * y) / 2.0,
        shade: face.shade,
    };

    let bottom_left = corner(-1.0, -1.0);
    let bottom_right = corner(1.0, -1.0);
    let top_right = corner(1.0, 1.0);
    let top_left = corner(-1.0, 1.0);

    [
        bottom_left,
        bottom_right,
        top_right,
        bottom_left,
        top_right,
        top_left,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_has_sides_of_one_unit() {
        let vertices = vertices();
        assert_eq!(vertices.len(), 36);
        for vertex in vertices {
            assert_eq!(vertex.position.abs(), Vec3::splat(0.5));
        }
    }

    #[test]
    fn triangles_face_outwards() {
        for triangle in vertices().chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| triangle[i].position);
            let normal = (b - a).cross(c - a);
            assert!(normal.dot(a + b + c) > 0.0);
        }
    }
}
