//! Draws the photo with Cahun's own code for the graphics processor, inside iced's window, and passes on how the pointer
//! moves it and the line of the wipe, and which place it picks.

use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use editor_core::part::Part;
use editor_core::placing::{End, Grip};
use iced::widget::shader::{self, Action, Viewport};
use iced::{Point, Rectangle, mouse, wgpu, window};

use crate::app::Message;
use crate::compose_view::{self, Hand};
use crate::photo_texture::{PhotoTexture, stride};
use crate::picture::{BYTES_PER_PIXEL, Picture};
use crate::previews::Size;
use crate::shapes::{self, Shapes};
use crate::state::{Event, ShownPhoto};
use crate::view::SURROUND;
use crate::wipe::{Labels, Line, Under, under};
use crate::zoom::{Place, physical_room};

/// How far a notch of a mouse wheel moves the photo, in logical pixels. It is what iced scrolls by.
const NOTCH: f32 = 60.0;

/// How far the pointer must move before it moves the photo and does not pick a place, in logical pixels, so that an
/// unsteady click still picks one.
const DRAG_START: f32 = 5.0;

/// The same before it moves the frame of a compose edit, or the protractor.
const FRAME_DRAG_START: f32 = 3.0;

/// The photo in the area it is given.
#[derive(Debug, Clone)]
pub struct PhotoView(pub ShownPhoto);

/// How many pictures of a photo there can be: an exact and a quick preview.
const LAYERS: usize = 2;

/// What the pointer holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    /// The photo, which last followed it here.
    Photo(Point),
    /// A place that letting go picks, unless the pointer moves away from it first.
    Place(Point),
    /// The line of the wipe, this many physical pixels to the left of the pointer.
    Line(f32),
    /// This part of a compose edit's frame, pressed here.
    Press(Grip, Point),
    /// The same once the pointer has moved far enough to drag it.
    Frame(Grip),
    /// The protractor, pressed here.
    ProtractorPress(Hand, Point),
    /// The same once the pointer has moved far enough.
    Protractor(Hand),
}

impl PhotoView {
    /// The pixel of the area under the pointer, which is at this place in the window. It is counted from the area's
    /// corner, and has a fraction.
    fn area_pixel(&self, pointer: Point, bounds: Rectangle) -> (f32, f32) {
        let scale = self.0.scale;
        let corner = area_corner(bounds * scale, self.room(bounds));
        let pixel = |at: f32, corner: i64| at * scale - corner as f32;
        (pixel(pointer.x, corner.0), pixel(pointer.y, corner.1))
    }

    fn room(&self, bounds: Rectangle) -> Size {
        physical_room((bounds.width, bounds.height), self.0.scale)
    }

    /// The column and row of the finished image under the pointer, which is at this place in the window. `None` beside
    /// the photo.
    fn photo_pixel(&self, pointer: Point, bounds: Rectangle) -> Option<(usize, usize)> {
        let ShownPhoto { full, zoom, .. } = self.0;
        let (x, y) = self.area_pixel(pointer, bounds);
        let place = zoom.place(full, self.room(bounds));
        place.photo_pixel((x.floor() as i64, y.floor() as i64), full)
    }

    /// Where the line of the wipe is in an area with this room. `None` while it is hidden.
    fn line(&self, room: Size) -> Option<Line> {
        let ShownPhoto {
            full, zoom, wipe, ..
        } = self.0;
        wipe?.line(&zoom.place(full, room), room)
    }

    /// How the photo lies on the screen.
    fn screen(&self, room: Size, scale: f32) -> compose_view::Screen {
        let ShownPhoto { full, zoom, .. } = self.0;
        compose_view::Screen::new(&zoom, full, room, scale)
    }

    /// Which place of the picture is under the pointer, which is at this place in the window. It can be beside the photo.
    fn picture_place(&self, pointer: Point, bounds: Rectangle) -> [f64; 2] {
        let screen = self.screen(self.room(bounds), self.0.scale);
        screen.picture_place(self.area_pixel(pointer, bounds))
    }

    /// Where the pointer, which is at this place in the window, is for this part of the protractor, as the events say it. `None` while it is not
    /// shown.
    fn protractor_place(&self, hand: Hand, pointer: Point, bounds: Rectangle) -> Option<[f64; 2]> {
        let screen = self.screen(self.room(bounds), self.0.scale);
        let at = self.area_pixel(pointer, bounds);
        let from_pivot = self.0.compose.as_ref()?.beside_pivot(&screen, at)?;
        Some(match hand {
            Hand::Turn => from_pivot,
            Hand::Pivot => screen.picture_place(at),
        })
    }

    /// What of a compose edit's frame a press takes hold of with the pointer at this place in the window.
    fn grip(&self, pointer: Point, bounds: Rectangle) -> Option<Grip> {
        let screen = self.screen(self.room(bounds), self.0.scale);
        let at = self.area_pixel(pointer, bounds);
        self.0.compose.as_ref()?.grip(&screen, at)
    }

    /// What a press takes hold of with the pointer at this place in the window.
    fn under(&self, pointer: Point, bounds: Rectangle) -> Under {
        // While a compose edit is in use, drags are for the protractor or the frame.
        if let Some(compose) = &self.0.compose {
            let screen = self.screen(self.room(bounds), self.0.scale);
            if let Some(hand) = compose.hand(&screen, self.area_pixel(pointer, bounds)) {
                return Under::Protractor(hand);
            }
            let grip = self.grip(pointer, bounds);
            return grip.map_or(Under::Nothing, Under::Frame);
        }
        let ShownPhoto {
            is_picking,
            can_move,
            scale,
            ..
        } = self.0;
        let line = self.line(self.room(bounds));
        let at = self.area_pixel(pointer, bounds);
        under(at, line.as_ref(), scale, is_picking, can_move)
    }
}

/// The pointer's shape over this part of a frame.
fn shape_for(grip: Grip, is_held: bool) -> mouse::Interaction {
    match (grip.across, grip.down) {
        (Some(_), None) => mouse::Interaction::ResizingHorizontally,
        (None, Some(_)) => mouse::Interaction::ResizingVertically,
        (Some(End::Start), Some(End::Start)) | (Some(End::End), Some(End::End)) => {
            mouse::Interaction::ResizingDiagonallyDown
        }
        (Some(_), Some(_)) => mouse::Interaction::ResizingDiagonallyUp,
        (None, None) if is_held => mouse::Interaction::Grabbing,
        (None, None) => mouse::Interaction::Grab,
    }
}

/// The pointer's shape for this part of the protractor.
fn shape_of(hand: Hand, is_held: bool) -> mouse::Interaction {
    match hand {
        Hand::Turn if is_held => mouse::Interaction::Grabbing,
        Hand::Turn => mouse::Interaction::Grab,
        Hand::Pivot => mouse::Interaction::Move,
    }
}

impl shader::Program<Message> for PhotoView {
    type State = Option<Hold>;
    type Primitive = Self;

    fn update(
        &self,
        held: &mut Option<Hold>,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let publish = |event| Action::publish(Message::State(event));
        let event = match event {
            iced::Event::Mouse(event) => event,
            iced::Event::Window(window::Event::RedrawRequested(now)) => {
                let Labels::Until(end) = self.0.labels else {
                    return None;
                };
                return Some(if *now < end {
                    Action::request_redraw_at(end)
                } else {
                    publish(Event::WipeLabelsOver)
                });
            }
            _ => return None,
        };
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let pressed = cursor.position_over(bounds);
                *held = pressed.and_then(|at| match self.under(at, bounds) {
                    Under::Line(beside) => Some(Hold::Line(beside)),
                    Under::Place => Some(Hold::Place(at)),
                    Under::Photo => Some(Hold::Photo(at)),
                    Under::Frame(grip) => Some(Hold::Press(grip, at)),
                    Under::Protractor(hand) => Some(Hold::ProtractorPress(hand, at)),
                    Under::Nothing => None,
                });
                // The pointer's shape changes, and the line gets labels.
                held.map(|hold| match hold {
                    Hold::Line(_) => publish(Event::WipeHeld),
                    _ => Action::request_redraw(),
                })
            }
            mouse::Event::CursorMoved { .. } => {
                let hold = held.as_mut()?;
                // It may leave the photo meanwhile.
                let now = cursor.land().position()?;
                let last = match *hold {
                    Hold::Line(beside) => {
                        // It may be hidden meanwhile.
                        let line = self.line(self.room(bounds))?;
                        let (x, _) = self.area_pixel(now, bounds);
                        return Some(publish(Event::WipeMoved(line.moved_to(x - beside))));
                    }
                    Hold::Press(_, at) if now.distance(at) < FRAME_DRAG_START => return None,
                    Hold::Press(grip, at) => {
                        *hold = Hold::Frame(grip);
                        let at = self.picture_place(at, bounds);
                        return Some(publish(Event::FramePressed(grip, at)));
                    }
                    Hold::Frame(_) => {
                        let at = self.picture_place(now, bounds);
                        return Some(publish(Event::FrameDragged(at)));
                    }
                    Hold::ProtractorPress(_, at) if now.distance(at) < FRAME_DRAG_START => {
                        return None;
                    }
                    Hold::ProtractorPress(hand, at) => {
                        *hold = Hold::Protractor(hand);
                        let at = self.protractor_place(hand, at, bounds)?;
                        return Some(publish(Event::ProtractorPressed(hand, at)));
                    }
                    Hold::Protractor(hand) => {
                        let at = self.protractor_place(hand, now, bounds)?;
                        return Some(publish(Event::ProtractorDragged(hand, at)));
                    }
                    Hold::Place(at) if now.distance(at) < DRAG_START => return None,
                    Hold::Place(last) | Hold::Photo(last) => last,
                };
                *hold = Hold::Photo(now);
                let moved = now - last;
                Some(publish(Event::PhotoDragged(moved.x, moved.y)))
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                let place = match held.take()? {
                    Hold::Line(_) => return Some(publish(Event::WipeReleased(Instant::now()))),
                    Hold::Frame(_) => {
                        let at = cursor.land().position();
                        let at = at.map(|at| self.picture_place(at, bounds));
                        return Some(publish(Event::FrameReleased(at)));
                    }
                    Hold::Protractor(hand) => {
                        let at = cursor.land().position();
                        let at = at.and_then(|at| self.protractor_place(hand, at, bounds));
                        return Some(publish(Event::ProtractorReleased(hand, at)));
                    }
                    // The picker may have been put away meanwhile.
                    Hold::Place(at) if self.0.is_picking => self.photo_pixel(at, bounds),
                    _ => None,
                };
                let pick = |place| publish(Event::PlacePicked(place));
                Some(place.map_or_else(Action::request_redraw, pick))
            }
            mouse::Event::WheelScrolled { delta } => {
                cursor.position_over(bounds).filter(|_| self.0.can_move)?;
                let event = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => Event::PhotoDragged(NOTCH * x, NOTCH * y),
                    mouse::ScrollDelta::Pixels { x, y } => Event::PhotoScrolled(x, y),
                };
                Some(publish(event).and_capture())
            }
            _ => None,
        }
    }

    fn draw(&self, _held: &Option<Hold>, _cursor: mouse::Cursor, _bounds: Rectangle) -> Self {
        self.clone()
    }

    fn mouse_interaction(
        &self,
        held: &Option<Hold>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        match held {
            Some(Hold::Photo(_)) if self.0.can_move => return mouse::Interaction::Grabbing,
            Some(Hold::Line(_)) => return mouse::Interaction::ResizingHorizontally,
            Some(Hold::Frame(grip) | Hold::Press(grip, _)) => return shape_for(*grip, true),
            Some(Hold::Protractor(hand) | Hold::ProtractorPress(hand, _)) => {
                return shape_of(*hand, true);
            }
            _ => {}
        }
        let under = cursor
            .position_over(bounds)
            .map(|at| self.under(at, bounds));
        match under {
            Some(Under::Line(_)) => mouse::Interaction::ResizingHorizontally,
            Some(Under::Place) => mouse::Interaction::Crosshair,
            Some(Under::Photo) => mouse::Interaction::Grab,
            Some(Under::Frame(grip)) => shape_for(grip, false),
            Some(Under::Protractor(hand)) => shape_of(hand, false),
            Some(Under::Nothing) | None => mouse::Interaction::None,
        }
    }
}

impl shader::Primitive for PhotoView {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let scale = viewport.scale_factor();
        let room = physical_room((bounds.width, bounds.height), scale);
        let corner = area_corner(*bounds * scale, room);
        let ShownPhoto {
            pictures,
            full,
            zoom,
            ..
        } = &self.0;
        let place = zoom.place(*full, room);
        // An area that does not start on a whole pixel can show a little of the next ones.
        let all = -1..i64::from(room.0) + 1;
        let line = self.line(room);
        let (left, right) = match &line {
            Some(line) => (all.start..line.x, line.x..all.end),
            None => (0..0, all),
        };
        // Where an exact preview has no left side, and a newer quick one over it does, both of its sides are the finished
        // image. That matters only at the edge of a photo that is moved right after a change.
        let left_pictures = pictures.iter();
        let left_pictures = left_pictures.map(|sides| sides.left.as_ref().unwrap_or(&sides.right));
        let right_pictures = pictures.iter().map(|sides| &sides.right);
        let sides: [(Vec<_>, _); 2] = [
            (left_pictures.collect(), left),
            (right_pictures.collect(), right),
        ];
        for (layers, (pictures, columns)) in pipeline.sides.iter_mut().zip(sides) {
            let layout = &pipeline.layout;
            for (at, layer) in layers.iter_mut().enumerate() {
                let picture = newest(&pictures, at, &place, room, &columns);
                layer.is_shown = picture.is_some();
                if let Some((picture, part, space)) = picture {
                    let stride = stride(picture.photo(), place.size, &space);
                    layer.show(picture, (&part, &space), stride, layout, device, queue);
                    let uniform = uniform(&place, corner, picture, stride, &columns);
                    queue.write_buffer(&layer.place, 0, &uniform);
                }
            }
        }
        let inside = (
            corner.0 as f32 - bounds.x * scale,
            corner.1 as f32 - bounds.y * scale,
        );
        let mut shapes = line.map_or_else(Vec::new, |line| line.shapes(inside, scale));
        if let Some(compose) = &self.0.compose {
            let screen = self.screen(room, scale);
            shapes.extend(compose.shapes(&screen, room, inside, SURROUND));
        }
        Shapes(shapes).prepare(&mut pipeline.line, device, queue, bounds, viewport);
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.render);
        let layers = pipeline.sides.iter().flatten();
        for layer in layers.filter(|layer| layer.is_shown) {
            if let Some(group) = &layer.group {
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        pipeline.line.draw(pass);
        true
    }
}

/// The picture with this number, if any of it is to be drawn in these columns of an area of the size `room`. It comes with
/// the part of its pixels that is, and with the part that would be if it were drawn in all columns. What is hidden behind
/// a later picture is not sent to the graphics processor.
fn newest<'a>(
    pictures: &[&'a Arc<Picture>],
    number: usize,
    place: &Place,
    room: Size,
    columns: &Range<i64>,
) -> Option<(&'a Arc<Picture>, Part, Part)> {
    let rows = -1..i64::from(room.1) + 1;
    let shown =
        |picture: &Picture| place.part_between(picture.photo(), columns.clone(), rows.clone());
    let covers =
        |picture: &&Arc<Picture>| shown(picture).is_some_and(|part| picture.part().holds(&part));
    let picture = *pictures.get(number)?;
    if pictures[number + 1..].iter().any(covers) {
        return None;
    }
    let whole = picture.part();
    let part = shown(picture)?.overlap(&whole)?;
    let space = place.visible(picture.photo(), room, 1)?.overlap(&whole)?;
    Some((picture, part.within(&whole), space.within(&whole)))
}

/// The physical pixel in the window at which an area starts, of which `room` is used.
fn area_corner(area: Rectangle, room: Size) -> (i64, i64) {
    // There is more only in an area larger than any that is used whole.
    let start = |edge: f32, side: f32, room: u32| {
        let unused = (side - room as f32).max(0.0).floor();
        (edge + (unused / 2.0).floor()).round() as i64
    };
    (
        start(area.x, area.width, room.0),
        start(area.y, area.height, room.1),
    )
}

/// What the shader is told about where the picture goes: its `Place`, in bytes. It is drawn only in these columns of the
/// area.
fn uniform(
    place: &Place,
    corner: (i64, i64),
    picture: &Picture,
    stride: usize,
    columns: &Range<i64>,
) -> Vec<u8> {
    let part = picture.part();
    let (photo, pixels) = (picture.photo(), picture.size());
    let numbers = [
        (corner.0 + place.corner.0) as i32,
        (corner.1 + place.corner.1) as i32,
        place.size.0 as i32,
        place.size.1 as i32,
        photo.0 as i32,
        photo.1 as i32,
        part.left as i32,
        part.top as i32,
        pixels.0 as i32,
        pixels.1 as i32,
        (corner.0 + columns.start) as i32,
        (corner.0 + columns.end) as i32,
        stride as i32,
        // The shader's structure ends on a multiple of 8 bytes.
        0,
    ];
    numbers.into_iter().flat_map(i32::to_ne_bytes).collect()
}

/// What the graphics processor keeps between frames.
#[derive(Debug)]
pub struct Pipeline {
    render: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// The left side of the wipe, and the right one, which is all of the photo while the wipe is hidden.
    sides: [[Layer; LAYERS]; 2],
    /// The line between them.
    line: shapes::Pipeline,
}

/// One of the pictures on the graphics processor.
#[derive(Debug)]
struct Layer {
    place: wgpu::Buffer,
    texture: Option<PhotoTexture>,
    group: Option<wgpu::BindGroup>,
    is_shown: bool,
}

impl Layer {
    /// Has the first of these parts of the picture on the graphics processor, with every `stride`th pixel, and room for the
    /// second.
    fn show(
        &mut self,
        picture: &Arc<Picture>,
        parts: (&Part, &Part),
        stride: usize,
        layout: &wgpu::BindGroupLayout,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) {
        let is_new = PhotoTexture::show(&mut self.texture, picture, parts, stride, device, queue);
        let Some(texture) = self.texture.as_ref().filter(|_| is_new) else {
            return;
        };
        self.group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("photo"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture.view()),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.place.as_entire_binding(),
                },
            ],
        }));
    }
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = shader_with_srgb!(device, "photo_view.wgsl");
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("photo"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });
        let render = render_pipeline(device, &module, &layout, format, None);
        let layer = || Layer {
            place: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("photo place"),
                size: 56,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            texture: None,
            group: None,
            is_shown: false,
        };
        let sides = std::array::from_fn(|_| std::array::from_fn(|_| layer()));
        Self {
            render,
            layout,
            sides,
            line: shapes::Pipeline::new(device, queue, format),
        }
    }
}

/// Sends a picture to the graphics processor.
pub fn texture(picture: &Picture, device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let (width, height) = picture.size();
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("photo"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(width * BYTES_PER_PIXEL),
        rows_per_image: None,
    };
    queue.write_texture(texture.as_image_copy(), picture.bytes(), layout, size);
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// A way to draw with this shader, whose vertices are made by `cover`, and its colors by `linear` or `encoded`,
/// depending on whether a window of this format applies sRGB's tone encoding itself. With `shapes`, it draws one of
/// them for each entry of a buffer like that, and lets through what is behind them where they are not opaque.
pub fn render_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    shapes: Option<wgpu::VertexBufferLayout<'_>>,
) -> wgpu::RenderPipeline {
    let blend = shapes.is_some().then_some(wgpu::BlendState::ALPHA_BLENDING);
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("photo"),
        bind_group_layouts: &[layout],
        push_constant_ranges: &[],
    });
    let fragment = if format.is_srgb() {
        "linear"
    } else {
        "encoded"
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("photo"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("cover"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: shapes.as_slice(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview: None,
        cache: None,
    })
}

/// A shader together with the functions of `srgb.wgsl`.
macro_rules! shader_with_srgb {
    ($device:expr, $file:literal) => {
        $device.create_shader_module(iced::wgpu::ShaderModuleDescriptor {
            label: Some($file),
            source: iced::wgpu::ShaderSource::Wgsl(
                concat!(include_str!("srgb.wgsl"), include_str!($file)).into(),
            ),
        })
    };
}
pub(crate) use shader_with_srgb;

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::compose::Guide;
    use iced::widget::shader::Program;

    use super::*;
    use crate::previews::Sides;
    use crate::screen::{Screen, WINDOW, skipped};
    use crate::wipe::Wipe;
    use crate::zoom::{Level, Zoom};

    /// An odd size, larger than the area in both directions and than one step of the texture's size.
    const FULL: Size = (701, 503);

    /// One of eight colors without any order for each pixel, so that blur and shifts cannot hide.
    fn scattered(column: usize, row: usize) -> [f32; 3] {
        let mixed = (column * 7919 + row * 104_729 + column * row * 31) % 1009;
        [1, 2, 4].map(|bit| f32::from(u8::from(mixed & bit != 0)))
    }

    /// The opposite colors.
    fn opposite(column: usize, row: usize) -> [f32; 3] {
        scattered(column, row).map(|value| 1.0 - value)
    }

    fn bytes(color: [f32; 3]) -> [u8; 4] {
        let [red, green, blue] = color.map(|value| (value * 255.0) as u8);
        [red, green, blue, 255]
    }

    fn whole(color: fn(usize, usize) -> [f32; 3]) -> Result<Arc<Picture>, Box<dyn Error>> {
        let size = (FULL.0 as usize, FULL.1 as usize);
        Ok(Arc::new(Picture::made_up(size, Part::whole(size), color)?))
    }

    fn view(pictures: &[Arc<Picture>], zoom: Zoom) -> PhotoView {
        let pictures = pictures.iter().map(|picture| Sides {
            left: None,
            right: Arc::clone(picture),
        });
        PhotoView(ShownPhoto {
            pictures: pictures.collect(),
            wipe: None,
            labels: Labels::Hidden,
            label_places: [None; 2],
            full: FULL,
            zoom,
            can_move: true,
            scale: 1.0,
            is_picking: false,
            compose: None,
        })
    }

    /// An area that does and one that does not lie on whole pixels, with how wide a logical pixel is.
    const AREAS: [(Rectangle, f32); 4] = [
        (area(0.0, 30.0, 400.0, 301.0), 1.0),
        (area(0.0, 15.0, 200.5, 150.0), 2.0),
        (area(3.0, 20.3, 301.0, 200.7), 1.5),
        (area(0.4, 0.0, 333.4, 256.0), 1.25),
    ];

    const fn area(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
        Rectangle {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn test_single_pixels_are_drawn_without_blur_or_shift() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let picture = whole(scattered)?;
        for (bounds, scale) in AREAS {
            let room = physical_room((bounds.width, bounds.height), scale);
            let physical = bounds * scale;
            let start = (physical.x.round() as i64, physical.y.round() as i64);
            for (level, side) in [(Level::Full, 1), (Level::Double, 2), (Level::Quadruple, 4)] {
                let mut zoom = Zoom::default();
                zoom.zoom_to(level, FULL, room);
                // The middle, small and large movements, and every corner.
                for moved in [
                    (0.0, 0.0),
                    (3.0, -2.0),
                    (-170.0, 90.0),
                    (1e6, 1e6),
                    (-1e6, 0.0),
                    (40.0, -1e6),
                    (1e6, 3.0),
                ] {
                    zoom.move_by(moved, FULL, room);
                    let drawn = screen.draw(&view(&[Arc::clone(&picture)], zoom), bounds, scale)?;
                    let corner = zoom.place(FULL, room).corner;
                    for y in 0..i64::from(room.1) {
                        for x in 0..i64::from(room.0) {
                            let at = (start.0 + x, start.1 + y);
                            let pixel = ((x - corner.0) / side, (y - corner.1) / side);
                            let expected = bytes(scattered(pixel.0 as usize, pixel.1 as usize));
                            let found = drawn[at.1 as usize * WINDOW + at.0 as usize];
                            assert_eq!(found, expected, "{level:?}, {bounds:?}, {moved:?}: {at:?}");
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_photo_pixel_is_the_one_drawn_under_the_pointer() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let picture = whole(scattered)?;
        for (bounds, scale) in AREAS {
            let room = physical_room((bounds.width, bounds.height), scale);
            for level in [Level::Full, Level::Double, Level::Quadruple] {
                let mut zoom = Zoom::default();
                zoom.zoom_to(level, FULL, room);
                zoom.move_by((-37.0, 21.0), FULL, room);
                let mut view = view(&[Arc::clone(&picture)], zoom);
                view.0.scale = scale;
                let drawn = screen.draw(&view, bounds, scale)?;
                for at in 0..2000 {
                    // All over the area but its very edge, in parts of a pixel too. An area can begin in the
                    // middle of a pixel, which is then not drawn.
                    let across = (at * 37 % 2000) as f32 / 2000.0;
                    let down = at as f32 / 2000.0;
                    let pointer = Point::new(
                        bounds.x + 1.0 + across * (bounds.width - 2.0),
                        bounds.y + 1.0 + down * (bounds.height - 2.0),
                    );
                    let pixel = view.photo_pixel(pointer, bounds);
                    let physical = ((pointer.x * scale) as usize, (pointer.y * scale) as usize);
                    let found = drawn[physical.1 * WINDOW + physical.0];
                    let expected = pixel.map_or([0; 4], |(x, y)| bytes(scattered(x, y)));
                    assert_eq!(found, expected, "{level:?}, {bounds:?}: {pointer:?}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_click_picks_a_place_and_dragging_still_moves_the_photo() {
        let bounds = area(10.0, 20.0, 100.0, 100.0);
        let mut view = view(&[], Zoom::default());
        view.0.full = (200, 100);
        view.0.is_picking = true;
        let pass_on = |view: &PhotoView, held: &mut Option<Hold>, event, at: (f32, f32)| {
            let cursor = mouse::Cursor::Available(Point::new(at.0, at.1));
            let action = view.update(held, &iced::Event::Mouse(event), bounds, cursor);
            match action?.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let position = Point::ORIGIN;
        let moved = mouse::Event::CursorMoved { position };
        let mut held = None;
        // Shown 100 x 50 pixels large, from 45 to 95. An unsteady click counts where it began.
        for can_move in [true, false] {
            view.0.can_move = can_move;
            assert!(pass_on(&view, &mut held, press, (30.0, 50.0)).is_none());
            assert!(pass_on(&view, &mut held, moved, (32.0, 53.0)).is_none());
            let picked = pass_on(&view, &mut held, release, (32.0, 53.0));
            assert!(
                matches!(picked, Some(Event::PlacePicked((41, 11)))),
                "{picked:?}"
            );
            assert!(held.is_none());
        }
        // Beside the photo.
        pass_on(&view, &mut held, press, (30.0, 30.0));
        assert!(pass_on(&view, &mut held, release, (30.0, 30.0)).is_none());
        // Once it has moved, it only moves the photo, even when it comes back.
        pass_on(&view, &mut held, press, (30.0, 50.0));
        for (to, expected) in [((38.0, 50.0), 8.0), ((30.0, 50.0), -8.0)] {
            let Some(Event::PhotoDragged(x, 0.0)) = pass_on(&view, &mut held, moved, to) else {
                panic!("not dragged");
            };
            assert_eq!(x, expected);
        }
        assert!(pass_on(&view, &mut held, release, (30.0, 50.0)).is_none());
        // Put away while the button was held.
        pass_on(&view, &mut held, press, (30.0, 50.0));
        view.0.is_picking = false;
        assert!(pass_on(&view, &mut held, release, (30.0, 50.0)).is_none());
    }

    #[test]
    fn test_quick_preview_of_a_part_is_drawn_only_in_its_place() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let (bounds, scale) = AREAS[0];
        let room = physical_room((bounds.width, bounds.height), scale);
        let size = (FULL.0 as usize, FULL.1 as usize);
        let part = Part {
            left: 100,
            top: 90,
            width: 350,
            height: 250,
        };
        let quick = Arc::new(Picture::made_up(size, part, opposite)?);
        let pictures = [whole(scattered)?, quick];
        for level in [Level::Full, Level::Double] {
            let mut zoom = Zoom::default();
            zoom.zoom_to(level, FULL, room);
            for moved in [(0.0, 0.0), (120.0, 45.0), (-1e6, 1e6), (700.0, -200.0)] {
                zoom.move_by(moved, FULL, room);
                let drawn = screen.draw(&view(&pictures, zoom), bounds, scale)?;
                let place = zoom.place(FULL, room);
                let side = i64::from(place.size.0 / FULL.0);
                for (x, y) in (0..301).flat_map(|y| (0..400).map(move |x| (x, y))) {
                    let column = ((x - place.corner.0) / side) as usize;
                    let row = ((y - place.corner.1) / side) as usize;
                    let is_quick = (part.left..part.right()).contains(&column)
                        && (part.top..part.bottom()).contains(&row);
                    let color = if is_quick { opposite } else { scattered };
                    let found = drawn[(30 + y) as usize * WINDOW + x as usize];
                    assert_eq!(found, bytes(color(column, row)), "{level:?}, {moved:?}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_wipe_shows_the_same_place_on_both_sides_of_its_line() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let size = (FULL.0 as usize, FULL.1 as usize);
        let part = Part {
            left: 100,
            top: 90,
            width: 350,
            height: 250,
        };
        /// As if each side had a quick preview with fewer colors.
        fn newer(column: usize, row: usize) -> [f32; 3] {
            let [red, _, blue] = scattered(column, row);
            [red, 0.0, blue]
        }
        fn newer_left(column: usize, row: usize) -> [f32; 3] {
            newer(column, row).map(|value| 1.0 - value)
        }
        let quick =
            |color: fn(usize, usize) -> [f32; 3]| Picture::made_up(size, part, color).map(Arc::new);
        let pictures = [
            Sides {
                left: Some(whole(opposite)?),
                right: whole(scattered)?,
            },
            Sides {
                left: Some(quick(newer_left)?),
                right: quick(newer)?,
            },
        ];
        for (bounds, scale) in AREAS {
            let room = physical_room((bounds.width, bounds.height), scale);
            let physical = bounds * scale;
            let start = (physical.x.round() as i64, physical.y.round() as i64);
            for (level, side) in [(Level::Full, 1), (Level::Double, 2)] {
                let mut zoom = Zoom::default();
                zoom.zoom_to(level, FULL, room);
                zoom.move_by((31.0, -22.0), FULL, room);
                let place = zoom.place(FULL, room);
                let whole = Wipe::default().line(&place, room).ok_or("no line")?;
                // Back and forth, so that textures get what comes into view on either side.
                for share in [0.5, 0.1, 0.9, 1.0, 0.0, 0.43] {
                    let wipe = whole.moved_to(share * room.0 as f32);
                    let mut view = view(&[], zoom);
                    view.0.pictures = pictures.to_vec();
                    view.0.wipe = Some(wipe);
                    let line = wipe.line(&place, room).ok_or("no line")?.x;
                    let drawn = screen.draw(&view, bounds, scale)?;
                    for (x, y) in (0..i64::from(room.1))
                        .flat_map(|y| (0..i64::from(room.0)).map(move |x| (x, y)))
                    {
                        // The line and its handle cover a little.
                        if (x - line).abs() <= (14.0 * scale) as i64 {
                            continue;
                        }
                        let column = ((x - place.corner.0) / side) as usize;
                        let row = ((y - place.corner.1) / side) as usize;
                        let is_quick = (part.left..part.right()).contains(&column)
                            && (part.top..part.bottom()).contains(&row);
                        let color = match (x < line, is_quick) {
                            (true, false) => opposite,
                            (true, true) => newer_left,
                            (false, false) => scattered,
                            (false, true) => newer,
                        };
                        let found = drawn[(start.1 + y) as usize * WINDOW + (start.0 + x) as usize];
                        let expected = bytes(color(column, row));
                        assert_eq!(found, expected, "{level:?}, {share}, {bounds:?}: {x}, {y}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_quick_previews_of_what_each_side_shows_leave_no_gap() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let (left, right) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let old = whole(|_, _| [0.0, 1.0, 0.0])?;
        let old = Sides {
            left: Some(Arc::clone(&old)),
            right: old,
        };
        for (bounds, scale) in AREAS {
            let room = physical_room((bounds.width, bounds.height), scale);
            let physical = bounds * scale;
            let start = (physical.x.round() as i64, physical.y.round() as i64);
            for level in Level::ALL {
                let mut zoom = Zoom::default();
                zoom.zoom_to(level, FULL, room);
                zoom.move_by((31.0, -22.0), FULL, room);
                let place = zoom.place(FULL, room);
                let middle = Wipe::default().line(&place, room).ok_or("no line")?;
                for share in [0.0, 0.37, 0.5, 1.0] {
                    let wipe = middle.moved_to(share * room.0 as f32);
                    let line = wipe.line(&place, room).ok_or("no line")?.x;
                    let seen = zoom.view(FULL, room, Some(line)).ok_or("no view")?;
                    for divisor in [1, 2] {
                        let size = seen.photo();
                        let made = (size.0.div_ceil(divisor), size.1.div_ceil(divisor));
                        let quick = |part: Part, color: [f32; 3]| {
                            let part = part.resized(size, made);
                            Picture::made_up(made, part, |_, _| color).map(Arc::new)
                        };
                        let quick = Sides {
                            left: Some(quick(seen.left.ok_or("no left side")?, left)?),
                            right: quick(seen.right, right)?,
                        };
                        let mut view = view(&[], zoom);
                        view.0.pictures = vec![old.clone(), quick];
                        view.0.wipe = Some(wipe);
                        let drawn = screen.draw(&view, bounds, scale)?;
                        let columns = place.corner.0.max(0)
                            ..(place.corner.0 + i64::from(place.size.0)).min(room.0.into());
                        let rows = place.corner.1.max(0)
                            ..(place.corner.1 + i64::from(place.size.1)).min(room.1.into());
                        for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
                            if (x - line).abs() <= (14.0 * scale) as i64 {
                                continue;
                            }
                            let found =
                                drawn[(start.1 + y) as usize * WINDOW + (start.0 + x) as usize];
                            let expected = bytes(if x < line { left } else { right });
                            assert_eq!(
                                found, expected,
                                "{level:?}, {share}, 1/{divisor}: {x}, {y}"
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_wipe_line_is_sharp_and_only_over_the_photo() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let black = whole(|_, _| [0.0; 3])?;
        // 701 x 503 fits as 100 x 72, in rows 14 to 85.
        let bounds = area(10.0, 0.0, 100.0, 100.0);
        let mut view = view(&[black], Zoom::default());
        view.0.wipe = Some(Wipe::default());
        let drawn = screen.draw(&view, bounds, 1.0)?;
        let pixel = |x: usize, y: usize| drawn[y * WINDOW + x];
        for y in 0..100 {
            let is_photo = (14..86).contains(&y);
            for x in [59, 60] {
                assert_eq!(pixel(x, y)[0] > 200, is_photo, "{x}, {y}");
            }
            if !(35..65).contains(&y) {
                for x in [57, 58, 61, 62] {
                    assert_eq!(pixel(x, y)[0], 0, "{x}, {y}");
                }
            }
        }
        // The handle in the middle.
        assert!(pixel(68, 46)[0] > 200);
        Ok(())
    }

    #[test]
    fn test_press_on_the_wipe_line_moves_it_and_not_the_photo() {
        let bounds = area(10.0, 20.0, 100.0, 100.0);
        let pass_on = |view: &PhotoView, held: &mut Option<Hold>, event, at: (f32, f32)| {
            let cursor = mouse::Cursor::Available(Point::new(at.0, at.1));
            let action = view.update(held, &iced::Event::Mouse(event), bounds, cursor);
            match action?.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let position = Point::ORIGIN;
        let moved = mouse::Event::CursorMoved { position };
        for can_move in [true, false] {
            let mut view = view(&[], Zoom::default());
            view.0.full = (200, 100);
            view.0.can_move = can_move;
            view.0.wipe = Some(Wipe::default());
            let mut held = None;
            // The line is at 60. It keeps its distance from the pointer, and does not go beyond the photo.
            let pressed = pass_on(&view, &mut held, press, (62.0, 50.0));
            assert!(matches!(pressed, Some(Event::WipeHeld)));
            for (to, expected) in [(72.0, 0.6), (37.0, 0.25), (500.0, 1.0), (-90.0, 0.0)] {
                let Some(Event::WipeMoved(wipe)) = pass_on(&view, &mut held, moved, (to, 90.0))
                else {
                    panic!("the line did not move");
                };
                let place = view.0.zoom.place(view.0.full, (100, 100));
                let line = wipe.line(&place, (100, 100)).map(|line| line.x);
                assert_eq!(line, Some((100.0 * expected) as i64));
            }
            // Hidden while it is held, it stays where it is.
            view.0.wipe = None;
            assert!(pass_on(&view, &mut held, moved, (72.0, 50.0)).is_none());
            let released = pass_on(&view, &mut held, release, (72.0, 50.0));
            assert!(matches!(released, Some(Event::WipeReleased(_))));
            assert!(held.is_none());
            // Beside the line, the photo moves if it can.
            view.0.wipe = Some(Wipe::default());
            pass_on(&view, &mut held, press, (80.0, 50.0));
            let dragged = pass_on(&view, &mut held, moved, (81.0, 50.0));
            assert_eq!(matches!(dragged, Some(Event::PhotoDragged(..))), can_move);
        }
    }

    #[test]
    fn test_press_on_the_frame_drags_it_in_pixels_of_the_picture() {
        let bounds = area(10.0, 20.0, 100.0, 100.0);
        let pass_on = |view: &PhotoView, held: &mut Option<Hold>, event, at: Option<(f32, f32)>| {
            let cursor = at.map_or(mouse::Cursor::Unavailable, |(x, y)| {
                mouse::Cursor::Available(Point::new(x, y))
            });
            let action = view.update(held, &iced::Event::Mouse(event), bounds, cursor);
            match action?.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let position = Point::ORIGIN;
        let moved = mouse::Event::CursorMoved { position };
        // Shown 100 x 50 pixels large, from 45 to 95. The frame is from (40, 53) to (80, 87) in the window.
        let mut view = view(&[], Zoom::default());
        view.0.full = (200, 100);
        let whole = Part::whole((200, 100));
        view.0.compose = Some(Box::new(compose_view::ComposeView {
            area: whole.corners(),
            frame: Some(Part {
                left: 60,
                top: 16,
                width: 80,
                height: 68,
            }),
            is_proposal: false,
            guide: Guide::None,
            pivot: None,
            is_turning: false,
        }));
        let mut held = None;
        // An unsteady click moves nothing.
        assert!(pass_on(&view, &mut held, press, Some((60.0, 70.0))).is_none());
        assert!(pass_on(&view, &mut held, moved, Some((62.0, 71.0))).is_none());
        assert!(pass_on(&view, &mut held, release, Some((62.0, 71.0))).is_none());
        assert!(held.is_none());
        let shape = |view: &PhotoView, held: &Option<Hold>, (x, y)| {
            let cursor = mouse::Cursor::Available(Point::new(x, y));
            view.mouse_interaction(held, bounds, cursor)
        };
        let resizing = mouse::Interaction::ResizingHorizontally;
        assert_eq!(shape(&view, &held, (80.0, 70.0)), resizing);
        assert_eq!(shape(&view, &held, (60.0, 70.0)), mouse::Interaction::Grab);
        assert_eq!(shape(&view, &held, (15.0, 50.0)), mouse::Interaction::None);
        pass_on(&view, &mut held, press, Some((80.0, 70.0)));
        let pressed = pass_on(&view, &mut held, moved, Some((85.0, 70.0)));
        let right = Grip {
            across: Some(End::End),
            down: None,
        };
        let Some(Event::FramePressed(grip, at)) = pressed else {
            panic!("not taken: {pressed:?}");
        };
        assert_eq!((grip, at), (right, [140.0, 50.0]));
        // It follows out of the area too, and keeps its shape there.
        let dragged = pass_on(&view, &mut held, moved, Some((200.0, 0.0)));
        assert!(matches!(dragged, Some(Event::FrameDragged([380.0, -90.0]))));
        assert_eq!(shape(&view, &held, (200.0, 0.0)), resizing);
        let released = pass_on(&view, &mut held, release, None);
        assert!(matches!(released, Some(Event::FrameReleased(None))));
        // Beside the frame, a press does nothing, even if the photo can be scrolled.
        view.0.can_move = true;
        pass_on(&view, &mut held, press, Some((15.0, 50.0)));
        assert!(held.is_none());
        let delta = mouse::ScrollDelta::Pixels { x: 3.0, y: 0.0 };
        let wheel = mouse::Event::WheelScrolled { delta };
        let scrolled = pass_on(&view, &mut held, wheel, Some((15.0, 50.0)));
        assert!(matches!(scrolled, Some(Event::PhotoScrolled(3.0, 0.0))));
    }

    #[test]
    fn test_press_on_the_protractor_moves_the_pivot_or_turns_the_photo() {
        let bounds = area(10.0, 20.0, 500.0, 500.0);
        let pass_on = |view: &PhotoView, held: &mut Option<Hold>, event, at: Option<(f32, f32)>| {
            let cursor = at.map_or(mouse::Cursor::Unavailable, |(x, y)| {
                mouse::Cursor::Available(Point::new(x, y))
            });
            let action = view.update(held, &iced::Event::Mouse(event), bounds, cursor);
            match action?.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let position = Point::ORIGIN;
        let moved = mouse::Event::CursorMoved { position };
        // Shown 500 x 250 pixels large, from 145 to 395 in the window. The pivot is at (260, 270) there.
        let mut view = view(&[], Zoom::default());
        view.0.full = (1000, 500);
        view.0.compose = Some(Box::new(compose_view::ComposeView {
            area: Part::whole((1000, 500)).corners(),
            frame: Some(Part::whole((1000, 500))),
            is_proposal: false,
            guide: Guide::None,
            pivot: Some([500.0, 250.0]),
            is_turning: false,
        }));
        let shape = |view: &PhotoView, held: &Option<Hold>, (x, y)| {
            let cursor = mouse::Cursor::Available(Point::new(x, y));
            view.mouse_interaction(held, bounds, cursor)
        };
        let mut held = None;
        for (start, near, far, hand, [from, to]) in [
            // Inside the ring, by places in the picture.
            (
                (260.0, 270.0),
                (262.0, 271.0),
                (300.0, 260.0),
                Hand::Pivot,
                [[500.0, 250.0], [580.0, 230.0]],
            ),
            // Near the edge of the frame, which cannot be dragged now, by the distance from the pivot.
            (
                (506.0, 270.0),
                (506.0, 272.0),
                (460.0, 470.0),
                Hand::Turn,
                [[246.0, 0.0], [200.0, 200.0]],
            ),
            // Beside the photo.
            (
                (260.0, 50.0),
                (261.0, 50.0),
                (20.0, 30.0),
                Hand::Turn,
                [[0.0, -220.0], [-240.0, -240.0]],
            ),
        ] {
            // An unsteady click does nothing.
            assert!(pass_on(&view, &mut held, press, Some(start)).is_none());
            assert!(pass_on(&view, &mut held, moved, Some(near)).is_none());
            assert!(pass_on(&view, &mut held, release, Some(near)).is_none());
            assert!(held.is_none());
            let (free, taken) = match hand {
                Hand::Pivot => (mouse::Interaction::Move, mouse::Interaction::Move),
                Hand::Turn => (mouse::Interaction::Grab, mouse::Interaction::Grabbing),
            };
            assert_eq!(shape(&view, &held, start), free);
            // Once it moves far enough, it counts from where it was pressed.
            pass_on(&view, &mut held, press, Some(start));
            let Some(Event::ProtractorPressed(pressed, at)) =
                pass_on(&view, &mut held, moved, Some(far))
            else {
                panic!("not taken");
            };
            assert_eq!((pressed, at), (hand, from));
            let Some(Event::ProtractorDragged(dragged, at)) =
                pass_on(&view, &mut held, moved, Some(far))
            else {
                panic!("not dragged");
            };
            assert_eq!((dragged, at), (hand, to));
            assert_eq!(shape(&view, &held, far), taken);
            let released = pass_on(&view, &mut held, release, None);
            assert!(
                matches!(released, Some(Event::ProtractorReleased(released, None)) if released == hand)
            );
            assert!(held.is_none());
        }
    }

    #[test]
    fn test_labels_end_on_time() {
        let mut view = view(&[], Zoom::default());
        let start = Instant::now();
        let drawn_at = |view: &PhotoView, seconds| {
            let now = start + std::time::Duration::from_secs_f32(seconds);
            let event = iced::Event::Window(window::Event::RedrawRequested(now));
            let bounds = area(0.0, 0.0, 100.0, 100.0);
            let action = view.update(&mut None, &event, bounds, mouse::Cursor::Unavailable);
            action.map(Action::into_inner)
        };
        for labels in [Labels::Hidden, Labels::Held] {
            view.0.labels = labels;
            assert!(drawn_at(&view, 60.0).is_none());
        }
        view.0.labels = Labels::released(start);
        // Until then, the window is asked to draw again at the end, even if nothing else happens.
        for seconds in [0.0, 4.9] {
            let end = window::RedrawRequest::At(start + std::time::Duration::from_secs(5));
            assert!(matches!(drawn_at(&view, seconds), Some((None, at, _)) if at == end));
        }
        let over = drawn_at(&view, 5.0);
        assert!(matches!(
            over,
            Some((Some(Message::State(Event::WipeLabelsOver)), ..))
        ));
    }

    #[test]
    fn test_full_size_picture_stands_in_while_the_photo_is_fitted() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        let (bounds, scale) = (area(10.0, 0.0, 100.0, 100.0), 1.0);
        let drawn = screen.draw(&view(&[whole(scattered)?], Zoom::default()), bounds, scale)?;
        // 701 x 503 fits as 100 x 72, in the middle. Around it, nothing is drawn.
        for (at, pixel) in drawn.iter().enumerate() {
            let inside = (10..110).contains(&(at % WINDOW)) && (14..86).contains(&(at / WINDOW));
            assert_eq!(pixel[3], if inside { 255 } else { 0 }, "{at}");
        }
        Ok(())
    }

    #[test]
    fn test_area_corner_is_on_a_whole_pixel() {
        assert_eq!(area_corner(area(0.0, 20.0, 11.0, 8.0), (11, 8)), (0, 20));
        assert_eq!(area_corner(area(0.4, 0.6, 10.9, 8.0), (10, 8)), (0, 1));
        // More than is used of any area.
        assert_eq!(area_corner(area(5.0, 0.0, 8201.0, 8.0), (8190, 8)), (10, 0));
    }

    #[test]
    fn test_pointer_and_wheel_move_the_photo_only_if_it_is_larger() {
        let bounds = area(10.0, 20.0, 100.0, 100.0);
        let passed_on = |can_move, held: &mut Option<Hold>, event, at: (f32, f32)| {
            let mut view = view(&[], Zoom::default());
            view.0.can_move = can_move;
            let cursor = mouse::Cursor::Available(Point::new(at.0, at.1));
            let action = view.update(held, &iced::Event::Mouse(event), bounds, cursor);
            match action?.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        let position = Point::ORIGIN;
        let moved = mouse::Event::CursorMoved { position };
        let lines = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
        let wheel = mouse::Event::WheelScrolled { delta: lines };
        let pixels = mouse::ScrollDelta::Pixels { x: 3.0, y: 4.0 };
        let trackpad = mouse::Event::WheelScrolled { delta: pixels };
        let mut held = None;
        assert!(passed_on(true, &mut held, moved, (50.0, 50.0)).is_none());
        // Pressed elsewhere.
        passed_on(true, &mut held, press, (5.0, 50.0));
        assert!(passed_on(true, &mut held, moved, (50.0, 50.0)).is_none());
        passed_on(true, &mut held, press, (50.0, 50.0));
        // It goes on outside the area.
        for (at, expected) in [((45.0, 52.0), (-5.0, 2.0)), ((0.0, 52.0), (-45.0, 0.0))] {
            let Some(Event::PhotoDragged(x, y)) = passed_on(true, &mut held, moved, at) else {
                panic!("not dragged");
            };
            assert_eq!((x, y), expected);
        }
        passed_on(true, &mut held, release, (0.0, 52.0));
        assert!(held.is_none());
        let scrolled = passed_on(true, &mut held, wheel, (50.0, 50.0));
        assert!(matches!(scrolled, Some(Event::PhotoDragged(0.0, -60.0))));
        let scrolled = passed_on(true, &mut held, trackpad, (50.0, 50.0));
        assert!(matches!(scrolled, Some(Event::PhotoScrolled(3.0, 4.0))));
        assert!(passed_on(true, &mut held, wheel, (5.0, 50.0)).is_none());
        // All of the photo is visible.
        passed_on(false, &mut held, press, (50.0, 50.0));
        assert!(held.is_none());
        assert!(passed_on(false, &mut held, wheel, (50.0, 50.0)).is_none());
    }
}
