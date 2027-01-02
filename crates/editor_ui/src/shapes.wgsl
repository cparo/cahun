// Draws lines, circles, quarters of ellipses, round knobs and rectangles, one over the other (`shapes`).

// The widget's width and height in logical pixels, and how many physical pixels one of them is wide.
@group(0) @binding(0) var<uniform> area: vec4<f32>;

// A line with round ends, a circle around its start, a quarter of an ellipse, or with a radius of zero a rectangle. All in logical pixels
// from the top left corner.
struct Shape {
    // The ends of the line, two opposite corners of the rectangle, or the middle of the ellipse and the corner of the box around its quarter.
    @location(0) ends: vec4<f32>,
    // A linear sRGB color and how opaque it is.
    @location(1) color: vec4<f32>,
    // Half of the line's width, and the radius of the circle. That is zero for a line, and below zero for a quarter of an ellipse.
    @location(2) radii: vec2<f32>,
}

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) @interpolate(flat) ends: vec4<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) radii: vec2<f32>,
}

// Two triangles that cover the shape, with room for its smooth edge.
@vertex
fn cover(@builtin(vertex_index) index: u32, shape: Shape) -> Corner {
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let edge = select(0.0, shape.radii.x + max(shape.radii.y, 0.0) + 1.0, shape.radii.x > 0.0);
    let low = min(shape.ends.xy, shape.ends.zw) - edge;
    let high = max(shape.ends.xy, shape.ends.zw) + edge;
    let at = mix(low, high, corners[index]);
    let place = at / area.xy;
    let position = vec4<f32>(place.x * 2.0 - 1.0, 1.0 - place.y * 2.0, 0.0, 1.0);
    return Corner(position, at, shape.ends, shape.color, shape.radii);
}

// How much of this pixel a quarter of an ellipse covers.
fn covered_by_quarter(corner: Corner) -> f32 {
    let size = corner.ends.zw - corner.ends.xy;
    // From the middle, with the quarter to the right and below.
    let at = (corner.at - corner.ends.xy) * sign(size);
    // The next quarter goes on beyond its two straight sides. A pixel right between them counts for both, so that none is left out.
    if (min(at.x, at.y) * area.z < -0.01) {
        return 0.0;
    }
    // How far the pixel is out, as a share of the ellipse, and how fast that changes from one place to the next.
    let radii = max(abs(size), vec2<f32>(1e-6));
    let share = length(at / radii);
    if (share < 0.5) {
        return 0.0;
    }
    let slope = length(at / (radii * radii)) / share;
    let outside = abs(share - 1.0) / slope - corner.radii.x;
    return clamp(0.5 - outside * area.z, 0.0, 1.0);
}

// How much of this pixel the shape covers.
fn covered(corner: Corner) -> f32 {
    if (corner.radii.x <= 0.0) {
        return 1.0;
    }
    if (corner.radii.y < 0.0) {
        return covered_by_quarter(corner);
    }
    let line = corner.ends.zw - corner.ends.xy;
    let start = corner.at - corner.ends.xy;
    let along = clamp(dot(start, line) / max(dot(line, line), 1e-9), 0.0, 1.0);
    let outside = abs(length(start - along * line) - corner.radii.y) - corner.radii.x;
    return clamp(0.5 - outside * area.z, 0.0, 1.0);
}

// For a window that applies sRGB's tone encoding itself.
@fragment
fn linear(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(corner.color.rgb, corner.color.a * covered(corner));
}

// For a window that takes encoded values.
@fragment
fn encoded(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(tone_encoded(corner.color.rgb), corner.color.a * covered(corner));
}
