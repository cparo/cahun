//! For tests of what the graphics processor draws: a window that is only an image.

use std::error::Error;

use iced::futures::executor::block_on;
use iced::widget::shader::{Pipeline as _, Primitive, Viewport};
use iced::{Rectangle, wgpu};

/// How wide and high the window is, in physical pixels.
pub const WINDOW: usize = 512;

/// A graphics processor that draws into an image.
pub struct Screen<P: Primitive> {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: P::Pipeline,
}

impl<P: Primitive> Screen<P> {
    /// `None` on a computer without any graphics processor.
    pub fn new() -> Result<Option<Self>, Box<dyn Error>> {
        let instance = wgpu::Instance::default();
        let Ok(adapter) = block_on(instance.request_adapter(&Default::default())) else {
            return Ok(None);
        };
        let (device, queue) = block_on(adapter.request_device(&Default::default()))?;
        let pipeline = P::Pipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        Ok(Some(Self {
            device,
            queue,
            pipeline,
        }))
    }

    /// Draws this in this area, given in logical pixels, as iced does it. Gives the window's pixels, row by
    /// row. Those that were not drawn are 0.
    pub fn draw(
        &mut self,
        drawn: &P,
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
        drawn.prepare(&mut self.pipeline, device, queue, &bounds, &viewport);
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
            Primitive::draw(drawn, &self.pipeline, &mut pass);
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

/// Says for a computer without a graphics processor that nothing was tested there.
pub fn skipped() -> Result<(), Box<dyn Error>> {
    eprintln!("no graphics processor here, so nothing is drawn and tested");
    Ok(())
}
