// A linear sRGB color with sRGB's tone encoding. The shaders that need it are built together with this file.
fn tone_encoded(color: vec3<f32>) -> vec3<f32> {
    let low = 12.92 * color;
    let high = 1.055 * pow(color, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(high, low, color <= vec3<f32>(0.0031308));
}
