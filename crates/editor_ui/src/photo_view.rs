//! Draws the photo with Cahun's own code for the graphics processor, inside iced's window, and passes on how the pointer
//! moves it, and which place it picks.

use std::sync::Arc;

use editor_core::part::Part;
use iced::widget::shader::{self, Action, Viewport};
use iced::{Point, Rectangle, mouse, wgpu};

use crate::app::Message;
use crate::photo_texture::{PhotoTexture, stride};
use crate::picture::{BYTES_PER_PIXEL, Picture};
use crate::previews::Size;
use crate::state::{Event, ShownPhoto};
use crate::zoom::{Place, physical_room};

/// How far a notch of a mouse wheel moves the photo, in logical pixels. It is what iced scrolls by.
const NOTCH: f32 = 60.0;

/// How far the pointer must move before it moves the photo and does not pick a place, in logical pixels, so that an
/// unsteady click still picks one.
const DRAG_START: f32 = 5.0;

/// The photo in the area it is given.
#[derive(Debug, Clone)]
pub struct PhotoView(pub ShownPhoto);

/// How many pictures of a photo there can be: an exact and a quick preview.
const LAYERS: usize = 2;

/// The pointer while it holds the photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hold {
    /// Where it was when the photo last followed it.
    last: Point,
    /// Whether letting go here picks the place.
    is_picking: bool,
}

impl PhotoView {
    /// The column and row of the finished image under the pointer, which is at this place in the window. `None` beside
    /// the photo.
    fn photo_pixel(&self, pointer: Point, bounds: Rectangle) -> Option<(usize, usize)> {
        let ShownPhoto {
            full, zoom, scale, ..
        } = self.0;
        let room = physical_room((bounds.width, bounds.height), scale);
        let corner = area_corner(bounds * scale, room);
        let pixel = |at: f32, corner: i64| (at * scale).floor() as i64 - corner;
        let pixel = (pixel(pointer.x, corner.0), pixel(pointer.y, corner.1));
        zoom.place(full, room).photo_pixel(pixel, full)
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
        let iced::Event::Mouse(event) = event else {
            return None;
        };
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let is_picking = self.0.is_picking;
                let pressed = cursor.position_over(bounds);
                let pressed = pressed.filter(|_| is_picking || self.0.can_move);
                *held = pressed.map(|last| Hold { last, is_picking });
                // The pointer's shape changes.
                held.map(|_| Action::request_redraw())
            }
            mouse::Event::CursorMoved { .. } => {
                let hold = held.as_mut()?;
                // It may leave the photo meanwhile.
                let now = cursor.land().position()?;
                if hold.is_picking && now.distance(hold.last) < DRAG_START {
                    return None;
                }
                hold.is_picking = false;
                let moved = now - std::mem::replace(&mut hold.last, now);
                Some(publish(Event::PhotoDragged(moved.x, moved.y)))
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                let hold = held.take()?;
                // The picker may have been put away meanwhile.
                let is_picked = hold.is_picking && self.0.is_picking;
                let place = is_picked.then(|| self.photo_pixel(hold.last, bounds));
                let pick = |place| publish(Event::PlacePicked(place));
                Some(place.flatten().map_or_else(Action::request_redraw, pick))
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
        let is_moving = held.is_some_and(|hold| !hold.is_picking) && self.0.can_move;
        if self.0.is_picking && !is_moving && cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else if is_moving {
            mouse::Interaction::Grabbing
        } else if self.0.can_move && cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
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
        let visible = |picture: &Picture| place.visible(picture.photo(), room, 1);
        // What is hidden behind a later picture is not sent.
        let covers = |picture: &Arc<Picture>| {
            visible(picture).is_some_and(|visible| picture.part().holds(&visible))
        };
        let first = pictures.iter().rposition(covers).unwrap_or(0);
        for (at, layer) in pipeline.layers.iter_mut().enumerate() {
            let picture = pictures.get(at).filter(|_| at >= first);
            let shown = picture.and_then(|picture| {
                let whole = picture.part();
                let part = visible(picture)?.overlap(&whole)?;
                Some((picture, part.within(&whole)))
            });
            layer.is_shown = shown.is_some();
            if let Some((picture, part)) = shown {
                let stride = stride(picture.photo(), place.size, &part);
                layer.show(picture, &part, stride, &pipeline.layout, device, queue);
                queue.write_buffer(&layer.place, 0, &uniform(&place, corner, picture, stride));
            }
        }
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.render);
        for layer in pipeline.layers.iter().filter(|layer| layer.is_shown) {
            if let Some(group) = &layer.group {
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        true
    }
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

/// What the shader is told about where the picture goes: its `Place`, in bytes.
fn uniform(place: &Place, corner: (i64, i64), picture: &Picture, stride: usize) -> Vec<u8> {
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
    layers: [Layer; LAYERS],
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
    /// Has this part of the picture on the graphics processor, with every `stride`th pixel.
    fn show(
        &mut self,
        picture: &Arc<Picture>,
        part: &Part,
        stride: usize,
        layout: &wgpu::BindGroupLayout,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) {
        let is_new = PhotoTexture::show(&mut self.texture, picture, part, stride, device, queue);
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
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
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
        let render = render_pipeline(device, &module, &layout, format);
        let layers = std::array::from_fn(|_| Layer {
            place: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("photo place"),
                size: 48,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            texture: None,
            group: None,
            is_shown: false,
        });
        Self {
            render,
            layout,
            layers,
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
/// depending on whether a window of this format applies sRGB's tone encoding itself.
pub fn render_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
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
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(format.into())],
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

    use iced::futures::executor::block_on;
    use iced::widget::shader::{Pipeline as _, Primitive, Program};

    use super::*;
    use crate::zoom::{Level, Zoom};

    /// An odd size, larger than the area in both directions and than one step of the texture's size.
    const FULL: Size = (701, 503);

    /// How wide and high the window is, in physical pixels.
    const WINDOW: usize = 512;

    /// A graphics processor that draws into an image.
    struct Screen {
        device: wgpu::Device,
        queue: wgpu::Queue,
        pipeline: Pipeline,
    }

    impl Screen {
        /// `None` on a computer without any graphics processor.
        fn new() -> Result<Option<Self>, Box<dyn Error>> {
            let instance = wgpu::Instance::default();
            let Ok(adapter) = block_on(instance.request_adapter(&Default::default())) else {
                return Ok(None);
            };
            let (device, queue) = block_on(adapter.request_device(&Default::default()))?;
            let pipeline = Pipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
            Ok(Some(Self {
                device,
                queue,
                pipeline,
            }))
        }

        /// Draws the photo in this area, given in logical pixels, as iced does it. Gives the window's pixels, row by
        /// row. Those that were not drawn are 0.
        fn draw(
            &mut self,
            view: &PhotoView,
            bounds: Rectangle,
            scale: f32,
        ) -> Result<Vec<[u8; 4]>, Box<dyn Error>> {
            let side = WINDOW as u32;
            let size = wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            };
            let target = self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let viewport = Viewport::with_physical_size(iced::Size::new(side, side), scale);
            let (device, queue) = (&self.device, &self.queue);
            view.prepare(&mut self.pipeline, device, queue, &bounds, &viewport);
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let to = target.create_view(&Default::default());
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &to,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                let area = bounds * scale;
                pass.set_viewport(area.x, area.y, area.width, area.height, 0.0, 1.0);
                let clip = area.snap().ok_or("nothing is visible")?;
                pass.set_scissor_rect(clip.x, clip.y, clip.width, clip.height);
                Primitive::draw(view, &self.pipeline, &mut pass);
            }
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (WINDOW * WINDOW * 4) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let layout = wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(side * 4),
                rows_per_image: None,
            };
            let to = wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout,
            };
            encoder.copy_texture_to_buffer(target.as_image_copy(), to, size);
            queue.submit([encoder.finish()]);
            buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            device.poll(wgpu::PollType::wait_indefinitely())?;
            let bytes = buffer.slice(..).get_mapped_range();
            Ok(bytes.as_chunks().0.to_vec())
        }
    }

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
        PhotoView(ShownPhoto {
            pictures: pictures.to_vec(),
            full: FULL,
            zoom,
            can_move: true,
            scale: 1.0,
            is_picking: false,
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

    /// Says for a computer without a graphics processor that nothing was tested there.
    fn skipped() -> Result<(), Box<dyn Error>> {
        eprintln!("no graphics processor here, so nothing is drawn and tested");
        Ok(())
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
