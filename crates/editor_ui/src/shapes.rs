//! Draws lines, circles, quarters of ellipses, round knobs and rectangles with Cahun's own code for the graphics processor. iced's own way to draw lines
//! needs crates that nothing else here does (ADR-0126).

use iced::widget::shader::{self, Viewport};
use iced::{Color, Rectangle, wgpu};

use crate::photo_view::{render_pipeline, shader_with_srgb};

/// A place in logical pixels to the right of and below the top left corner of what is drawn.
pub type Place = (f32, f32);

/// A line with round ends, a circle, a quarter of an ellipse, or with a radius of zero a rectangle between two opposite corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// One end, the middle of a circle or an ellipse, or a corner.
    pub from: Place,
    /// The other end, the corner of the box around a quarter of an ellipse, or the opposite corner.
    pub to: Place,
    /// What it is filled with. It can be partly transparent.
    pub color: Color,
    /// Half the width of the line.
    pub radius: f32,
    /// The radius of the circle that the line makes. It is zero for a straight one, and [`QUARTER`](Self::QUARTER) for a quarter of an
    /// ellipse.
    pub ring: f32,
}

impl Shape {
    /// How many numbers the graphics processor gets for it.
    const NUMBERS: usize = 10;

    /// Stands for a radius in a quarter of an ellipse, which is as large as its box.
    const QUARTER: f32 = -1.0;

    /// A rectangle between two opposite corners.
    pub fn rectangle(from: Place, to: Place, color: Color) -> Self {
        Self::line(from, to, 0.0, color)
    }

    /// A line with round ends. If they are at the same place, it is a disk.
    pub fn line(from: Place, to: Place, radius: f32, color: Color) -> Self {
        Self {
            from,
            to,
            color,
            radius,
            ring: 0.0,
        }
    }

    /// A circle around this place, drawn with a line that is twice `radius` wide.
    pub fn circle(middle: Place, ring: f32, radius: f32, color: Color) -> Self {
        Self {
            ring,
            ..Self::line(middle, middle, radius, color)
        }
    }

    /// A quarter of an ellipse around `middle`, drawn with a line that is twice `radius` wide. It fills the box from there to `corner`, and
    /// ends flat on the box's two sides that meet in the middle. So two quarters that go on from each other there meet without a gap.
    pub fn quarter(middle: Place, corner: Place, radius: f32, color: Color) -> Self {
        Self {
            ring: Self::QUARTER,
            ..Self::line(middle, corner, radius, color)
        }
    }

    fn numbers(&self) -> [f32; Self::NUMBERS] {
        let [red, green, blue, opacity] = self.color.into_linear();
        let (from, to) = (self.from, self.to);
        [
            from.0,
            from.1,
            to.0,
            to.1,
            red,
            green,
            blue,
            opacity,
            self.radius,
            self.ring,
        ]
    }
}

/// What the graphics processor is to draw, from back to front.
#[derive(Debug)]
pub struct Shapes(pub Vec<Shape>);

impl shader::Primitive for Shapes {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let area = [bounds.width, bounds.height, viewport.scale_factor(), 0.0];
        queue.write_buffer(&pipeline.area, 0, &bytes(area));
        let shapes: Vec<u8> = (self.0.iter())
            .flat_map(|shape| bytes(shape.numbers()))
            .collect();
        if pipeline.shapes.size() < shapes.len() as u64 {
            pipeline.shapes = shape_buffer(device, shapes.len().next_power_of_two() as u64);
        }
        queue.write_buffer(&pipeline.shapes, 0, &shapes);
        pipeline.count = self.0.len() as u32;
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pipeline.draw(pass);
        true
    }
}

fn bytes(numbers: impl IntoIterator<Item = f32>) -> Vec<u8> {
    numbers.into_iter().flat_map(f32::to_ne_bytes).collect()
}

/// Room for shapes, in bytes.
fn shape_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("shapes"),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// What the graphics processor keeps between frames.
#[derive(Debug)]
pub struct Pipeline {
    render: wgpu::RenderPipeline,
    area: wgpu::Buffer,
    group: wgpu::BindGroup,
    shapes: wgpu::Buffer,
    /// How many shapes there are.
    count: u32,
}

impl Pipeline {
    /// Draws the shapes that were prepared last.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.render);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.shapes.slice(..));
        pass.draw(0..6, 0..self.count);
    }
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = shader_with_srgb!(device, "shapes.wgsl");
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shapes"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x2];
        let shape = wgpu::VertexBufferLayout {
            array_stride: (Shape::NUMBERS * size_of::<f32>()) as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        };
        let render = render_pipeline(device, &module, &layout, format, Some(shape));
        let area = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shapes"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shapes"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: area.as_entire_binding(),
            }],
        });
        Self {
            render,
            area,
            group,
            shapes: shape_buffer(device, 1 << 15),
            count: 0,
        }
    }
}
