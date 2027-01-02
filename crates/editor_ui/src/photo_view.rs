//! Draws the photo with Cahun's own code for the graphics processor, inside iced's window.

use std::sync::Arc;

use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, mouse, wgpu};

use crate::picture::{BYTES_PER_PIXEL, Picture};

/// The photo in the middle of the area it is given.
#[derive(Debug, Clone)]
pub struct PhotoView {
    /// What to draw.
    pub picture: Arc<Picture>,
    /// How wide and high to draw it, in physical pixels. At the picture's own size, each of its pixels fills
    /// one of the screen's.
    pub size: (u32, u32),
}

impl<Message> shader::Program<Message> for PhotoView {
    type State = ();
    type Primitive = Self;

    fn draw(&self, _state: &(), _cursor: mouse::Cursor, _bounds: Rectangle) -> Self {
        self.clone()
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
        if !pipeline.holds(&self.picture) {
            pipeline.upload(&self.picture, device, queue);
        }
        let place = place(*bounds * viewport.scale_factor(), self.size);
        let bytes: Vec<u8> = place.into_iter().flat_map(i32::to_ne_bytes).collect();
        queue.write_buffer(&pipeline.place, 0, &bytes);
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        if let Some((_, group)) = &pipeline.uploaded {
            pass.set_pipeline(&pipeline.render);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
        true
    }
}

/// Where a photo of this size goes in an area, both in physical pixels: the left and top edge, the width and
/// the height. Always whole pixels, so that the photo's pixels meet the screen's.
fn place(area: Rectangle, (width, height): (u32, u32)) -> [i32; 4] {
    let start = |edge: f32, room: f32, side: u32| (edge + (room - side as f32) / 2.0).round();
    [
        start(area.x, area.width, width) as i32,
        start(area.y, area.height, height) as i32,
        width as i32,
        height as i32,
    ]
}

/// What the graphics processor keeps between frames.
#[derive(Debug)]
pub struct Pipeline {
    render: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    place: wgpu::Buffer,
    uploaded: Option<(Arc<Picture>, wgpu::BindGroup)>,
}

impl Pipeline {
    /// Whether this picture is the one that was sent last.
    fn holds(&self, picture: &Arc<Picture>) -> bool {
        let uploaded = self.uploaded.as_ref();
        uploaded.is_some_and(|(uploaded, _)| Arc::ptr_eq(uploaded, picture))
    }

    /// Sends a picture to the graphics processor, in place of the last.
    fn upload(&mut self, picture: &Arc<Picture>, device: &wgpu::Device, queue: &wgpu::Queue) {
        let view = texture(picture, device, queue);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("photo"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.place.as_entire_binding(),
                },
            ],
        });
        self.uploaded = Some((Arc::clone(picture), group));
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
        let place = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("photo place"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            render,
            layout,
            place,
            uploaded: None,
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
    use iced::{Point, Size};

    use super::*;

    #[test]
    fn test_place_centers_on_whole_pixels() {
        let area = |x, y, width, height| Rectangle::new(Point::new(x, y), Size::new(width, height));
        assert_eq!(place(area(0.0, 0.0, 10.0, 8.0), (10, 4)), [0, 2, 10, 4]);
        // An odd remainder, and an area that does not start on a whole pixel.
        assert_eq!(place(area(0.0, 20.0, 11.0, 8.0), (10, 8)), [1, 20, 10, 8]);
        assert_eq!(place(area(0.4, 0.3, 10.0, 8.0), (10, 8)), [0, 0, 10, 8]);
        // A photo still too large for an area that has just shrunk.
        assert_eq!(place(area(0.0, 0.0, 6.0, 8.0), (10, 8)), [-2, 0, 10, 8]);
    }
}
