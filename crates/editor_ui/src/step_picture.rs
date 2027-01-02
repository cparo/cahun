//! Draws the strip's pictures with Cahun's own code for the graphics processor. iced's widget for images needs a crate
//! that nothing else here does.

use std::sync::Arc;

use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, mouse, wgpu};

use crate::photo_view::{render_pipeline, shader_with_srgb, texture};
use crate::picture::Picture;
use crate::strip::Share;

/// This part of a picture, which fills its whole area.
#[derive(Debug, Clone)]
pub struct StepPicture(pub Arc<Picture>, pub Share);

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
        // While the frame of a compose edit moves, the same picture shows another part each time.
        let can_hold = |held: &&mut Uploaded| {
            Arc::ptr_eq(&held.picture, &self.0) && (!held.is_shown || held.part == self.1)
        };
        match pipeline.uploaded.iter_mut().find(can_hold) {
            Some(held) => {
                held.is_shown = true;
                held.part = self.1;
                queue.write_buffer(&held.place, 0, &bytes(self.1));
            }
            None => pipeline.upload(self, device, queue),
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
    /// The part of it that is seen, and where the graphics processor has that.
    part: Share,
    place: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// Whether it is part of the frame being drawn.
    is_shown: bool,
}

impl Uploaded {
    fn holds(&self, wanted: &StepPicture) -> bool {
        Arc::ptr_eq(&self.picture, &wanted.0) && self.part == wanted.1
    }
}

fn bytes(part: Share) -> Vec<u8> {
    part.into_iter().flat_map(f32::to_ne_bytes).collect()
}

impl Pipeline {
    fn upload(&mut self, shown: &StepPicture, device: &wgpu::Device, queue: &wgpu::Queue) {
        let StepPicture(picture, part) = shown;
        let view = texture(picture, device, queue);
        let place = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("step picture"),
            size: size_of::<Share>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&place, 0, &bytes(*part));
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
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: place.as_entire_binding(),
                },
            ],
        });
        self.uploaded.push(Uploaded {
            picture: Arc::clone(picture),
            part: *part,
            place,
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
                entry(
                    2,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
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

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::part::Part;

    use super::*;
    use crate::screen::{Screen, WINDOW, skipped};
    use crate::strip::WHOLE;

    #[test]
    fn test_step_picture_shows_only_its_part() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::new()? else {
            return skipped();
        };
        // White from 20 to 60 across and 10 to 30 down, in black.
        let color = |x: usize, y: usize| {
            let is_inside = (20..60).contains(&x) && (10..30).contains(&y);
            [f32::from(u8::from(is_inside)); 3]
        };
        let picture = Arc::new(Picture::made_up((80, 40), Part::whole((80, 40)), color)?);
        let bounds = Rectangle {
            x: 10.0,
            y: 20.0,
            width: 200.0,
            height: 100.0,
        };
        // The same picture is used again with another part each time.
        for (part, expected) in [
            ([0.25, 0.25, 0.5, 0.5], [255; 2]),
            (WHOLE, [0, 255]),
            ([0.75, 0.0, 0.25, 1.0], [0; 2]),
            ([0.25, 0.25, 0.5, 0.5], [255; 2]),
        ] {
            let pixels = screen.draw(&StepPicture(Arc::clone(&picture), part), bounds, 1.0)?;
            // The first pixel of the area, and its middle.
            let found = [(10, 20), (110, 70)].map(|(x, y): (usize, usize)| pixels[y * WINDOW + x]);
            assert_eq!(found.map(|pixel| pixel[0]), expected, "{part:?}");
        }
        Ok(())
    }
}
