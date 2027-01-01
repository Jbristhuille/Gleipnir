// Draws the letters of the texts. Each one is a rectangle showing a part of the atlas.

/// In pixels.
@group(0) @binding(0) var<uniform> window_size: vec2f;
/// The images of all letters. They give how much of each pixel is covered.
@group(0) @binding(1) var atlas: texture_2d<f32>;

/// Positions and sizes are in pixels, from the top left corner.
struct Letter {
    @location(0) position: vec2f,
    @location(1) size: vec2f,
    @location(2) atlas_position: vec2f,
    @location(3) color: vec3f,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) atlas_position: vec2f,
    @location(1) color: vec3f,
}

@vertex
fn vertex_main(@builtin(vertex_index) index: u32, letter: Letter) -> VertexOutput {
    // The four corners, in the order of a triangle strip.
    let corner = vec2f(f32(index % 2), f32(index / 2));
    let offset = corner * letter.size;
    let window_fraction = (letter.position + offset) / window_size;

    var output: VertexOutput;
    // The card expects -1 to 1, with Y going up.
    output.position = vec4f(window_fraction.x * 2.0 - 1.0, 1.0 - window_fraction.y * 2.0, 0.0, 1.0);
    output.atlas_position = letter.atlas_position + offset;
    output.color = letter.color;
    return output;
}

@fragment
fn fragment_main(input: VertexOutput) -> @location(0) vec4f {
    // Letters are drawn at their exact size: one pixel of the atlas is one pixel of the window.
    let coverage = textureLoad(atlas, vec2u(input.atlas_position), 0).r;
    return vec4f(input.color, coverage);
}
