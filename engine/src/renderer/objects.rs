//! Drawing of the objects of a scene.

use std::mem::size_of;

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{Mat4, Vec3};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, Buffer, BufferDescriptor, BufferUsages,
    CompareFunction, DepthStencilState, Device, Face, FragmentState, MultisampleState,
    PrimitiveState, Queue, RenderPass, RenderPipeline, RenderPipelineDescriptor, TextureFormat,
    VertexBufferLayout, VertexState, VertexStepMode, include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use super::DEPTH_FORMAT;
use crate::{
    cube::{self, Vertex},
    scene::{Object, Shape},
};

/// Room for this many objects is reserved at first. It grows when a scene has more.
const INITIAL_CAPACITY: usize = 256;

/// An object of the scene, laid out as the shader expects it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    position: Vec3,
    size: Vec3,
    /// Linear red, green and blue.
    color: Vec3,
}

impl From<&Object> for Instance {
    fn from(object: &Object) -> Self {
        Self {
            position: object.position,
            size: object.size,
            color: object.color.to_linear(),
        }
    }
}

/// What the graphics card needs to draw the objects. The geometry of a shape is sent once, and
/// drawn as many times as there are objects with a single order.
pub struct Objects {
    pipeline: RenderPipeline,
    /// Holds the camera matrix, updated before each image.
    view_projection: Buffer,
    /// Gives the shader access to the camera matrix.
    bindings: BindGroup,
    cube_vertices: Buffer,
    cube_vertex_count: u32,
    /// The cubes of the current image, and their copy on the graphics card.
    cubes: Vec<Instance>,
    cube_buffer: Buffer,
}

impl Objects {
    /// Sends the shapes to the graphics card, and prepares how to draw them.
    pub fn new(device: &Device, color_format: TextureFormat) -> Self {
        let pipeline = create_pipeline(device, color_format);

        let view_projection = device.create_buffer(&BufferDescriptor {
            label: Some("view projection"),
            size: size_of::<Mat4>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: Some("object bindings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: view_projection.as_entire_binding(),
            }],
        });

        let vertices = cube::vertices();
        let cube_vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("cube vertices"),
            contents: cast_slice(&vertices),
            usage: BufferUsages::VERTEX,
        });

        Self {
            pipeline,
            view_projection,
            bindings,
            cube_vertices,
            cube_vertex_count: vertices.len() as u32,
            cubes: Vec::with_capacity(INITIAL_CAPACITY),
            cube_buffer: create_instance_buffer(device, INITIAL_CAPACITY),
        }
    }

    /// Sends the camera and the objects of the next image.
    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        view_projection: Mat4,
        objects: &[Object],
    ) {
        queue.write_buffer(&self.view_projection, 0, bytes_of(&view_projection));

        self.cubes.clear();
        for object in objects {
            match object.shape {
                Shape::Cube => self.cubes.push(object.into()),
            }
        }

        let data: &[u8] = cast_slice(&self.cubes);
        if data.len() as u64 > self.cube_buffer.size() {
            self.cube_buffer = create_instance_buffer(device, self.cubes.len().next_power_of_two());
        }
        queue.write_buffer(&self.cube_buffer, 0, data);
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.cube_vertices.slice(..));
        pass.set_vertex_buffer(1, self.cube_buffer.slice(..));
        pass.draw(0..self.cube_vertex_count, 0..self.cubes.len() as u32);
    }
}

fn create_instance_buffer(device: &Device, capacity: usize) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("object instances"),
        size: (capacity * size_of::<Instance>()) as u64,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Describes how triangles become pixels: shader, data layout, hidden faces and depth.
fn create_pipeline(device: &Device, color_format: TextureFormat) -> RenderPipeline {
    let shader = device.create_shader_module(include_wgsl!("objects.wgsl"));

    let vertex_layout = VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32],
    };
    let instance_layout = VertexBufferLayout {
        array_stride: size_of::<Instance>() as u64,
        step_mode: VertexStepMode::Instance,
        attributes: &vertex_attr_array![2 => Float32x3, 3 => Float32x3, 4 => Float32x3],
    };
    let vertex = VertexState {
        module: &shader,
        entry_point: Some("vertex_main"),
        compilation_options: Default::default(),
        buffers: &[Some(vertex_layout), Some(instance_layout)],
    };
    let fragment = FragmentState {
        module: &shader,
        entry_point: Some("fragment_main"),
        compilation_options: Default::default(),
        targets: &[Some(color_format.into())],
    };

    // Faces turned away from the camera are never visible on a closed shape.
    let primitive = PrimitiveState {
        cull_mode: Some(Face::Back),
        ..Default::default()
    };
    // Only keep a point if nothing closer has been drawn.
    let depth_stencil = DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(true),
        depth_compare: Some(CompareFunction::Less),
        stencil: Default::default(),
        bias: Default::default(),
    };

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("objects"),
        layout: None,
        vertex,
        primitive,
        depth_stencil: Some(depth_stencil),
        multisample: MultisampleState::default(),
        fragment: Some(fragment),
        multiview_mask: None,
        cache: None,
    })
}
