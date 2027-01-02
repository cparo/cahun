// Draws one of the strip's pictures over all of its area.

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_between: sampler;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
}

// One triangle that covers the whole area, with the picture's place at each corner.
@vertex
fn cover(@builtin(vertex_index) index: u32) -> Corner {
    let at = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return Corner(vec4<f32>(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0), at);
}

// For a window that applies sRGB's tone encoding itself.
@fragment
fn linear(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(picture, smooth_between, corner.at).rgb, 1.0);
}

// For a window that takes encoded values.
@fragment
fn encoded(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(tone_encoded(textureSample(picture, smooth_between, corner.at).rgb), 1.0);
}
