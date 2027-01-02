//! Draws the strip's pictures with Cahun's own code for the graphics processor. iced's widget for images needs a crate
//! that nothing else here does.

use std::sync::Arc;

use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, mouse, wgpu};

use crate::photo_view::{render_pipeline, shader_with_srgb, texture};
use crate::picture::Picture;

/// A picture that fills its whole area.
#[derive(Debug, Clone)]
pub struct StepPicture(pub Arc<Picture>);

impl<Message> shader::Program<Message> for StepPicture {
    type State = ();
    type Primitive = Self;

    fn draw(&self, _state: &(), _cursor: mouse::Cursor, _bounds: Rectangle) -> Self {
        self.clone()
    }
}

impl shader::Primitive for StepPicture {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &Viewport,
    ) {
        match pipeline.uploaded.iter_mut().find(|held| held.holds(self)) {
            Some(held) => held.is_shown = true,
            None => pipeline.upload(&self.0, device, queue),
        }
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        if let Some(held) = pipeline.uploaded.iter().find(|held| held.holds(self)) {
            pass.set_pipeline(&pipeline.render);
            pass.set_bind_group(0, &held.group, &[]);
            pass.draw(0..3, 0..1);
        }
        true
    }
}

/// What the graphics processor keeps between frames.
#[derive(Debug)]
pub struct Pipeline {
    render: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uploaded: Vec<Uploaded>,
}

/// A picture that was sent to the graphics processor.
#[derive(Debug)]
struct Uploaded {
    picture: Arc<Picture>,
    group: wgpu::BindGroup,
    /// Whether it is part of the frame being drawn.
    is_shown: bool,
}

impl Uploaded {
    fn holds(&self, wanted: &StepPicture) -> bool {
        Arc::ptr_eq(&self.picture, &wanted.0)
    }
}

impl Pipeline {
    fn upload(&mut self, picture: &Arc<Picture>, device: &wgpu::Device, queue: &wgpu::Queue) {
        let view = texture(picture, device, queue);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("step picture"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.uploaded.push(Uploaded {
            picture: Arc::clone(picture),
            group,
            is_shown: true,
        });
    }
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = shader_with_srgb!(device, "step_picture.wgsl");
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("step picture"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let render = render_pipeline(device, &module, &layout, format, None);
        // On a screen with half as many pixels, this gives each of them the average of four.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("step picture"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        Self {
            render,
            layout,
            sampler,
            uploaded: Vec::new(),
        }
    }

    /// Drops the pictures that were not part of the last frame, such as those scrolled out of view.
    fn trim(&mut self) {
        self.uploaded
            .retain_mut(|held| std::mem::take(&mut held.is_shown));
    }
}
