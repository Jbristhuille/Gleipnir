//! Drawing of the objects of a scene.

use std::mem::size_of;

use bytemuck::{bytes_of, cast_slice};
use glam::Mat4;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, Buffer, BufferDescriptor, BufferUsages,
    CompareFunction, DepthStencilState, Device, Face, FragmentState, MultisampleState,
    PrimitiveState, Queue, RenderPass, RenderPipeline, RenderPipelineDescriptor, TextureFormat,
    VertexBufferLayout, VertexState, VertexStepMode, include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use super::DEPTH_FORMAT;
use crate::cube::{self, Vertex};

/// What the graphics card needs to draw the cube.
pub struct Cube {
    pipeline: RenderPipeline,
    vertices: Buffer,
    vertex_count: u32,
    /// Holds the camera matrix, updated before each image.
    view_projection: Buffer,
    /// Gives the shader access to the camera matrix.
    bindings: BindGroup,
}

impl Cube {
    /// Sends the cube to the graphics card, and prepares how to draw it.
    pub fn new(device: &Device, color_format: TextureFormat) -> Self {
        let pipeline = create_pipeline(device, color_format);

        let vertices = cube::vertices();
        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("cube vertices"),
            contents: cast_slice(&vertices),
            usage: BufferUsages::VERTEX,
        });

        let view_projection = device.create_buffer(&BufferDescriptor {
            label: Some("view projection"),
            size: size_of::<Mat4>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: Some("cube bindings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: view_projection.as_entire_binding(),
            }],
        });

        Self {
            pipeline,
            vertices: vertex_buffer,
            vertex_count: vertices.len() as u32,
            view_projection,
            bindings,
        }
    }

    /// Sends what changes from one image to the next.
    pub fn prepare(&self, queue: &Queue, view_projection: Mat4) {
        queue.write_buffer(&self.view_projection, 0, bytes_of(&view_projection));
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.vertex_count, 0..1);
    }
}

/// Describes how triangles become pixels: shader, data layout, hidden faces and depth.
fn create_pipeline(device: &Device, color_format: TextureFormat) -> RenderPipeline {
    let shader = device.create_shader_module(include_wgsl!("objects.wgsl"));

    let vertex_layout = VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3],
    };
    let vertex = VertexState {
        module: &shader,
        entry_point: Some("vertex_main"),
        compilation_options: Default::default(),
        buffers: &[Some(vertex_layout)],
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
        label: Some("cube"),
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
