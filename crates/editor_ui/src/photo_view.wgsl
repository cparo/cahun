// Draws the photo from the pixels of a picture of it, or of a part of it.

struct Place {
    // Where the whole photo is in the window, in physical pixels.
    corner: vec2<i32>,
    size: vec2<i32>,
    // The size of the whole photo in the picture's pixels, and the part of it that the picture has.
    photo: vec2<i32>,
    first: vec2<i32>,
    pixels: vec2<i32>,
    // The columns of the window in which it is drawn, from the first to before the second.
    columns: vec2<i32>,
    // Only every so many of the picture's pixels are in the texture.
    stride: i32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> place: Place;

// One triangle that covers the whole photo area.
@vertex
fn cover(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

// The photo's linear sRGB color at this physical pixel: always that of one pixel, never a mix. With whole numbers, each
// pixel at 100% gets its own, and above that a square. Elsewhere the picture has the size that is shown, or is stretched
// only until one that does is ready.
fn color(position: vec4<f32>) -> vec3<f32> {
    let pixel_of_window = vec2<i32>(floor(position.xy));
    if pixel_of_window.x < place.columns.x || pixel_of_window.x >= place.columns.y {
        discard;
    }
    let at = pixel_of_window - place.corner;
    if any(at < vec2<i32>(0)) || any(at >= place.size) {
        discard;
    }
    let pixel = at * place.photo / place.size - place.first;
    if any(pixel < vec2<i32>(0)) || any(pixel >= place.pixels) {
        discard;
    }
    // Places in the texture start over at its edges (`photo_texture`).
    let texel = (pixel / place.stride) % vec2<i32>(textureDimensions(picture));
    return textureLoad(picture, texel, 0).rgb;
}

// For a window that applies sRGB's tone encoding itself.
@fragment
fn linear(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(color(position), 1.0);
}

// For a window that takes encoded values.
@fragment
fn encoded(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(tone_encoded(color(position)), 1.0);
}
