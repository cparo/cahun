// Draws the photo, one of its pixels for each physical pixel of the screen.

// Where the photo is in the window, in physical pixels.
struct Place {
    corner: vec2<i32>,
    size: vec2<i32>,
}

@group(0) @binding(0) var photo: texture_2d<f32>;
@group(0) @binding(1) var<uniform> place: Place;

// One triangle that covers the whole photo area.
@vertex
fn cover(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

// The photo's linear sRGB color at this physical pixel. The picture is stretched only while one that fits is
// being made.
fn color(position: vec4<f32>) -> vec3<f32> {
    let at = vec2<i32>(floor(position.xy)) - place.corner;
    if any(at < vec2<i32>(0)) || any(at >= place.size) {
        discard;
    }
    let pixel = at * vec2<i32>(textureDimensions(photo)) / place.size;
    return textureLoad(photo, pixel, 0).rgb;
}

// For a window that applies sRGB's tone encoding itself.
@fragment
fn linear(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(color(position), 1.0);
}

// For a window that takes encoded values.
@fragment
fn encoded(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let value = color(position);
    let low = 12.92 * value;
    let high = 1.055 * pow(value, vec3<f32>(1.0 / 2.4)) - 0.055;
    return vec4<f32>(select(high, low, value <= vec3<f32>(0.0031308)), 1.0);
}
