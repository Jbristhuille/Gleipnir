// Draws the objects of a scene. The same shape is drawn once per object.

/// Turns world positions into screen positions.
@group(0) @binding(0) var<uniform> view_projection: mat4x4f;

struct Vertex {
    @location(0) position: vec3f,
    @location(1) shade: f32,
}

struct Object {
    @location(2) position: vec3f,
    @location(3) size: vec3f,
    @location(4) color: vec3f,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
}

@vertex
fn vertex_main(vertex: Vertex, object: Object) -> VertexOutput {
    let world_position = object.position + vertex.position * object.size;

    var output: VertexOutput;
    output.position = view_projection * vec4f(world_position, 1.0);
    output.color = object.color * vertex.shade;
    return output;
}

@fragment
fn fragment_main(input: VertexOutput) -> @location(0) vec4f {
    return vec4f(input.color, 1.0);
}
