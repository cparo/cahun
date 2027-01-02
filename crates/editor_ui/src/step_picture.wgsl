// Draws a part of one of the strip's pictures over all of its area.

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_between: sampler;
// The left and top edge of the part, and its width and height, as shares of the picture's.
@group(0) @binding(2) var<uniform> part: vec4<f32>;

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

// The picture's color at this place of the area. None of what lies beside the part is mixed in.
fn color(at: vec2<f32>) -> vec3<f32> {
    let half_pixel = min(0.5 / vec2<f32>(textureDimensions(picture)), part.zw / 2.0);
    let place = part.xy + at * part.zw;
    let inside = clamp(place, part.xy + half_pixel, part.xy + part.zw - half_pixel);
    return textureSample(picture, smooth_between, inside).rgb;
}

// For a window that applies sRGB's tone encoding itself.
@fragment
fn linear(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(color(corner.at), 1.0);
}

// For a window that takes encoded values.
@fragment
fn encoded(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(tone_encoded(color(corner.at)), 1.0);
}
