//! The visible part of a picture on the graphics processor.
//!
//! A full-size photo can be larger than the largest texture, and sending all of it takes long. So the texture has room for
//! the visible part only. A pixel's place in it is its place in the picture, started over at the texture's edges
//! (modulo its size). So when the photo moves, what stays visible stays where it is, and only what comes into view is sent.

use std::ops::Range;
use std::sync::{Arc, Weak};

use editor_core::part::Part;
use iced::wgpu;

use crate::picture::{BYTES_PER_PIXEL, Picture};

/// The largest texture that every graphics processor iced accepts can hold.
const MAX_SIDE: usize = 8192;

/// Textures have sides of a multiple of this, so that not every new size of the window needs a new one.
const SIDE_STEP: usize = 256;

/// The visible part of a picture, as it was sent last.
#[derive(Debug)]
pub struct PhotoTexture {
    texture: wgpu::Texture,
    /// The picture, which may be gone by now.
    picture: Weak<Picture>,
    stride: usize,
    /// What the texture holds, in every `stride`th pixel of the picture.
    held: Option<Part>,
}

impl PhotoTexture {
    /// An empty texture with room for a part of this size.
    fn new(device: &wgpu::Device, part: &Part) -> Self {
        let side = |side: usize| side.next_multiple_of(SIDE_STEP).min(MAX_SIDE) as u32;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("photo"),
            size: wgpu::Extent3d {
                width: side(part.width),
                height: side(part.height),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Self {
            texture,
            picture: Weak::new(),
            stride: 1,
            held: None,
        }
    }

    /// Sends what is missing of the first of these parts of the picture, of which every `stride`th pixel is shown across
    /// and down. Takes another texture if there is none or it has no room for the second part, which holds the first, and
    /// then gives true.
    pub fn show(
        slot: &mut Option<Self>,
        picture: &Arc<Picture>,
        (part, room): (&Part, &Part),
        stride: usize,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> bool {
        let (wanted, room) = (every(stride, part), every(stride, room));
        let has_room = |held: &Self| {
            let size = held.texture.size();
            size.width as usize >= room.width && size.height as usize >= room.height
        };
        let is_new = !slot.as_ref().is_some_and(has_room);
        if is_new {
            *slot = None;
        }
        let this = slot.get_or_insert_with(|| Self::new(device, &room));
        // A weak reference keeps the address taken, so that no other picture can be mistaken for this one.
        if !std::ptr::eq(this.picture.as_ptr(), Arc::as_ptr(picture)) || this.stride != stride {
            this.picture = Arc::downgrade(picture);
            this.stride = stride;
            this.held = None;
        }
        let size = this.texture.size();
        let size = (size.width as usize, size.height as usize);
        for missing in missing(&wanted, this.held) {
            for (piece, place) in pieces(&missing, size) {
                this.send(&pixels(picture, &piece, stride), &piece, place, queue);
            }
        }
        this.held = Some(wanted);
        is_new
    }

    /// What a shader reads it with.
    pub fn view(&self) -> wgpu::TextureView {
        self.texture
            .create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// Writes these bytes, which are the pixels of `piece`, to the place that starts at this column and row.
    fn send(&self, bytes: &[u8], piece: &Part, (x, y): (usize, usize), queue: &wgpu::Queue) {
        let to = wgpu::TexelCopyTextureInfo {
            origin: wgpu::Origin3d {
                x: x as u32,
                y: y as u32,
                z: 0,
            },
            ..self.texture.as_image_copy()
        };
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(piece.width as u32 * BYTES_PER_PIXEL),
            rows_per_image: None,
        };
        let size = wgpu::Extent3d {
            width: piece.width as u32,
            height: piece.height as u32,
            depth_or_array_layers: 1,
        };
        queue.write_texture(to, bytes, layout, size);
    }
}

/// Of how many pixels across and down one is sent, for a picture of the whole photo with the size `photo` that is shown
/// with the size `shown`. It is more than 1 only when far more pixels are there than are shown, which lasts until the
/// picture for that size is ready.
pub fn stride(photo: (u32, u32), shown: (u32, u32), part: &Part) -> usize {
    let mut stride = (photo.0 / shown.0).min(photo.1 / shown.1).max(1) as usize;
    while every(stride, part).width.max(every(stride, part).height) > MAX_SIDE {
        stride += 1;
    }
    stride
}

/// This part of a picture, counted in every `stride`th pixel.
fn every(stride: usize, part: &Part) -> Part {
    let line = |start: usize, end: usize| (start / stride, (end - 1) / stride + 1 - start / stride);
    let (left, width) = line(part.left, part.right());
    let (top, height) = line(part.top, part.bottom());
    Part {
        left,
        top,
        width,
        height,
    }
}

/// The part with these columns and rows, if it has any pixels.
fn part(columns: Range<usize>, rows: Range<usize>) -> Option<Part> {
    (!columns.is_empty() && !rows.is_empty()).then(|| Part {
        left: columns.start,
        top: rows.start,
        width: columns.len(),
        height: rows.len(),
    })
}

/// Parts that make up what is in `wanted` and not in `held`.
fn missing(wanted: &Part, held: Option<Part>) -> Vec<Part> {
    let Some(both) = held.and_then(|held| held.overlap(wanted)) else {
        return vec![*wanted];
    };
    let columns = wanted.left..wanted.right();
    let sides = [
        part(columns.clone(), wanted.top..both.top),
        part(columns, both.bottom()..wanted.bottom()),
        part(wanted.left..both.left, both.top..both.bottom()),
        part(both.right()..wanted.right(), both.top..both.bottom()),
    ];
    sides.into_iter().flatten().collect()
}

/// The pieces in which this part goes into a texture of this width and height, where places start over at its edges. Each
/// comes with its column and row in the texture. The part must not be larger than the texture.
fn pieces(whole: &Part, (width, height): (usize, usize)) -> Vec<(Part, (usize, usize))> {
    let cut = |start: usize, end: usize, side: usize| {
        let edge = (start / side + 1) * side;
        [start..end.min(edge), edge..end]
    };
    let mut pieces = Vec::new();
    for rows in cut(whole.top, whole.bottom(), height) {
        for columns in cut(whole.left, whole.right(), width) {
            let place = (columns.start % width, rows.start % height);
            pieces.extend(part(columns, rows.clone()).map(|part| (part, place)));
        }
    }
    pieces
}

/// The bytes of these pixels, counted in every `stride`th one of the picture.
fn pixels(picture: &Picture, part: &Part, stride: usize) -> Vec<u8> {
    let (all, _) = picture.bytes().as_chunks::<{ BYTES_PER_PIXEL as usize }>();
    let mut pixels = Vec::with_capacity(part.width * part.height);
    for row in part.top..part.bottom() {
        let line = &all[row * stride * picture.part().width..][..picture.part().width];
        let line = &line[part.left * stride..];
        if stride == 1 {
            pixels.extend_from_slice(&line[..part.width]);
        } else {
            pixels.extend(line.iter().step_by(stride).take(part.width));
        }
    }
    pixels.into_flattened()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part with these columns and rows.
    fn of(columns: Range<usize>, rows: Range<usize>) -> Part {
        Part {
            left: columns.start,
            top: rows.start,
            width: columns.len(),
            height: rows.len(),
        }
    }

    #[test]
    fn test_missing_is_each_pixel_that_is_not_held_once() {
        let wanted = of(10..20, 10..18);
        for held in [
            of(10..20, 10..18),
            of(13..25, 10..18),
            of(5..12, 8..11),
            of(12..15, 12..14),
            of(0..40, 0..40),
            of(20..30, 10..18),
        ] {
            let parts = missing(&wanted, Some(held));
            for row in 0..30 {
                for column in 0..40 {
                    let pixel = of(column..column + 1, row..row + 1);
                    let sent = parts.iter().filter(|part| part.holds(&pixel)).count();
                    let is_missing = wanted.holds(&pixel) && !held.holds(&pixel);
                    assert_eq!(sent, usize::from(is_missing), "{held:?}: {pixel:?}");
                }
            }
        }
        assert_eq!(missing(&wanted, None), [wanted]);
    }

    #[test]
    fn test_pieces_start_over_at_the_edges_of_the_texture() {
        let size = (16, 8);
        let inside = of(17..30, 8..16);
        assert_eq!(pieces(&inside, size), [(inside, (1, 0))]);
        assert_eq!(
            pieces(&of(10..26, 6..14), size),
            [
                (of(10..16, 6..8), (10, 6)),
                (of(16..26, 6..8), (0, 6)),
                (of(10..16, 8..14), (10, 0)),
                (of(16..26, 8..14), (0, 0)),
            ]
        );
    }

    #[test]
    fn test_stride_sends_no_more_than_is_needed_or_fits() {
        let whole = |(width, height): (u32, u32)| of(0..width as usize, 0..height as usize);
        for (photo, shown, expected) in [
            ((3000, 2000), (3000, 2000), 1),
            ((3000, 2000), (6000, 4000), 1),
            ((6000, 4000), (3100, 2067), 1),
            ((6000, 4000), (3000, 2000), 2),
            ((6000, 4000), (600, 400), 10),
            ((12_000, 8000), (6500, 4333), 2),
        ] {
            assert_eq!(stride(photo, shown, &whole(photo)), expected, "{photo:?}");
        }
        assert_eq!(every(4, &of(7..9, 4..13)), of(1..3, 1..4));
    }
}
