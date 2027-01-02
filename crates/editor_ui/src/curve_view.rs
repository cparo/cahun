//! Draws a tone curve in its grid with Cahun's own code for the graphics processor, and passes on what the pointer does
//! there. iced's own way to draw lines needs crates that nothing else here does (ADR-0126).
//!
//! Patent condition (ADR-0092, ADR-0142): the histogram behind the curve is only for the user to look at. What is
//! calculated from it here are the heights of its bars, and nothing that a curve, a point or a suggestion could come
//! from.

use editor_core::histogram::Histogram;
use editor_core::tone_curve::{Position, ToneCurve};
use iced::widget::shader::{self, Action, Viewport};
use iced::{Color, Rectangle, mouse, wgpu};

use crate::app::Message;
use crate::curve_changes::Side;
use crate::curve_pointer::{
    GRID, MARGIN, Place, STOP, Under, WIDGET, handle_place, outline, place, under,
};
use crate::photo_view::{render_pipeline, shader_with_srgb};
use crate::state::Event;

/// Behind everything.
const BACKGROUND: Color = Color::from_rgb(0.09, 0.09, 0.09);

/// A line at every stop.
const LINE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.025);

/// The lines where the input or the output is white.
const WHITE_LINE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.25);

/// Where the output is the input.
const UNCHANGED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.08);

/// The bars of the histogram.
const BAR: Color = Color::from_rgba(0.62, 0.66, 0.74, 0.35);

/// The curve, and the points that are not selected.
const CURVE: Color = Color::from_rgb(0.92, 0.92, 0.92);

/// The selected point, its handles and the lines to them.
const SELECTED: Color = Color::from_rgb(1.0, 0.68, 0.25);

/// Around points and handles, so that they stand out from the curve.
const RIM: Color = BACKGROUND;

/// Half the width of a point, and of a handle.
const KNOBS: (f32, f32) = (4.5, 3.5);

/// The width of the rim around them.
const RIM_WIDTH: f32 = 1.5;

/// A line with round ends, or with a radius of zero a rectangle between two opposite corners.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    from: Place,
    to: Place,
    color: Color,
    radius: f32,
}

impl Shape {
    /// How many numbers the graphics processor gets for it.
    const NUMBERS: usize = 9;

    fn rectangle(from: Place, to: Place, color: Color) -> Self {
        Self::line(from, to, 0.0, color)
    }

    fn line(from: Place, to: Place, radius: f32, color: Color) -> Self {
        Self {
            from,
            to,
            color,
            radius,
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
        ]
    }
}

/// The grid with a tone curve.
#[derive(Debug, Clone)]
pub struct CurveView {
    /// The curve.
    pub curve: ToneCurve,
    /// Its selected point, if any.
    pub point: Option<usize>,
    /// Whether the pointer holds something of it.
    pub is_held: bool,
    /// The lightness that reaches the curve, once that is known.
    pub histogram: Option<Histogram>,
}

impl CurveView {
    /// Everything that is drawn, from back to front.
    fn shapes(&self) -> Vec<Shape> {
        let (low, high) = (MARGIN, MARGIN + GRID);
        let mut shapes = vec![Shape::rectangle((0.0, 0.0), (WIDGET, WIDGET), BACKGROUND)];
        shapes.extend(self.histogram.iter().flat_map(bars));
        let white = place(Position::new(0.0, 0.0));
        for stop in 0..=(GRID / STOP) as u8 {
            let at = MARGIN + f32::from(stop) * STOP;
            // Lines with whole numbers of pixels are sharp.
            let color = |is_white| if is_white { WHITE_LINE } else { LINE };
            let (down, across) = (color(at == white.0), color(at == white.1));
            shapes.push(Shape::rectangle((at, low), (at + 1.0, high + 1.0), down));
            shapes.push(Shape::rectangle((low, at), (high + 1.0, at + 1.0), across));
        }
        shapes.push(Shape::line((low, high), (high, low), 0.5, UNCHANGED));
        let outline = outline(&self.curve);
        let lines = outline.windows(2);
        shapes.extend(lines.map(|pair| Shape::line(pair[0], pair[1], 1.0, CURVE)));
        let knob = |at, radius, color| {
            let rim = Shape::line(at, at, radius + RIM_WIDTH, RIM);
            [rim, Shape::line(at, at, radius, color)]
        };
        let points = self.curve.points();
        for point in points {
            shapes.extend(knob(place(point.at), KNOBS.0, CURVE));
        }
        if let Some(point) = self.point.and_then(|point| points.get(point)) {
            let middle = place(point.at);
            let handles = Side::BOTH.map(|side| handle_place(point, side));
            for at in handles.into_iter().flatten() {
                shapes.push(Shape::line(middle, at, 0.75, SELECTED));
            }
            for at in handles.into_iter().flatten() {
                shapes.extend(knob(at, KNOBS.1, SELECTED));
            }
            shapes.extend(knob(middle, KNOBS.0 + 0.5, SELECTED));
        }
        shapes
    }
}

/// The bars of a histogram. The highest one of the grid is as high as the grid. What is darker or brighter than the
/// grid is a bar in the margin beside it, which is cut off if it is higher.
fn bars(histogram: &Histogram) -> Vec<Shape> {
    let bins = histogram.bins();
    let most = bins.iter().copied().max().unwrap_or(0).max(1);
    let bar = |from: f32, to: f32, count: u32| {
        let share = (count as f32 / most as f32).min(1.0);
        let top = MARGIN + GRID * (1.0 - share);
        (count > 0).then(|| Shape::rectangle((from, top), (to, MARGIN + GRID), BAR))
    };
    let width = GRID / Histogram::BINS as f32;
    let inside = bins.iter().enumerate().filter_map(|(at, count)| {
        let from = |at: usize| MARGIN + at as f32 * width;
        bar(from(at), from(at + 1), *count)
    });
    let below = bar(1.0, MARGIN - 2.0, histogram.below());
    let above = bar(MARGIN + GRID + 2.0, WIDGET - 1.0, histogram.above());
    inside.chain(below).chain(above).collect()
}

impl shader::Program<Message> for CurveView {
    /// Whether the pointer was pressed here and not let go yet.
    type State = bool;
    type Primitive = Shapes;

    fn update(
        &self,
        is_pressed: &mut bool,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let publish = |event| Some(Action::publish(Message::State(event)));
        // While something is held, the pointer may be anywhere.
        let at = || {
            let at = cursor.land().position()?;
            Some((at.x - bounds.x, at.y - bounds.y))
        };
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let pressed = cursor.position_in(bounds)?;
                *is_pressed = true;
                publish(Event::CurvePressed((pressed.x, pressed.y)))
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) if *is_pressed => {
                publish(Event::CurveDragged(at()?))
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                std::mem::take(is_pressed).then_some(())?;
                publish(Event::CurveReleased(at()))
            }
            _ => None,
        }
    }

    fn draw(&self, _is_pressed: &bool, _cursor: mouse::Cursor, _bounds: Rectangle) -> Shapes {
        Shapes(self.shapes())
    }

    fn mouse_interaction(
        &self,
        _is_pressed: &bool,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.is_held {
            return mouse::Interaction::Grabbing;
        }
        let under = cursor
            .position_in(bounds)
            .map(|at| under(&self.curve, self.point, (at.x, at.y)));
        match under {
            Some(Under::Part) => mouse::Interaction::Grab,
            Some(Under::Curve) => mouse::Interaction::Crosshair,
            Some(Under::Nothing) | None => mouse::Interaction::None,
        }
    }
}

/// What the graphics processor is to draw, from back to front.
#[derive(Debug)]
pub struct Shapes(Vec<Shape>);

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
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.render);
        pass.set_bind_group(0, &pipeline.group, &[]);
        pass.set_vertex_buffer(0, pipeline.shapes.slice(..));
        pass.draw(0..6, 0..self.0.len() as u32);
        true
    }
}

fn bytes(numbers: impl IntoIterator<Item = f32>) -> Vec<u8> {
    numbers.into_iter().flat_map(f32::to_ne_bytes).collect()
}

/// Room for shapes, in bytes.
fn shape_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("tone curve"),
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
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = shader_with_srgb!(device, "curve_view.wgsl");
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tone curve"),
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
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32];
        let shape = wgpu::VertexBufferLayout {
            array_stride: (Shape::NUMBERS * size_of::<f32>()) as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        };
        let render = render_pipeline(device, &module, &layout, format, Some(shape));
        let area = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tone curve"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tone curve"),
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
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use iced::Point;
    use iced::widget::shader::Program;

    use super::*;
    use crate::curve_changes::tests::curves;
    use crate::curve_pointer::Hold;
    use crate::screen::{Screen, WINDOW, skipped};

    fn view(curve: ToneCurve, point: Option<usize>) -> CurveView {
        CurveView {
            curve,
            point,
            is_held: false,
            histogram: None,
        }
    }

    #[test]
    fn test_points_and_handles_are_drawn_where_they_can_be_pressed() -> Result<(), Box<dyn Error>> {
        let Some(mut screen) = Screen::<Shapes>::new()? else {
            return skipped();
        };
        for curve in curves()? {
            for (number, point) in curve.points().iter().enumerate() {
                let view = view(curve.clone(), Some(number));
                for (left, top, scale) in [(0.0, 0.0, 1.0), (10.0, 20.5, 1.5)] {
                    let bounds = Rectangle {
                        x: left,
                        y: top,
                        width: WIDGET,
                        height: WIDGET,
                    };
                    let pixels = screen.draw(&Shapes(view.shapes()), bounds, scale)?;
                    let handles = Side::BOTH.map(|side| handle_place(point, side));
                    for at in handles.into_iter().flatten().chain([place(point.at)]) {
                        let pixel = |at: f32, start: f32| ((at + start) * scale) as usize;
                        let (column, row) = (pixel(at.0, left), pixel(at.1, top));
                        let [red, green, blue, _] = pixels[row * WINDOW + column];
                        let is_selected = red > 240 && (160..190).contains(&green) && blue < 80;
                        assert!(is_selected, "{at:?}: {red}, {green}, {blue}");
                        let hold = Hold::new(&curve, Some(number), at).ok_or("nothing there")?;
                        assert_eq!(hold.point(), number);
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_update_follows_what_it_holds_out_of_the_grid() {
        const PRESS: mouse::Event = mouse::Event::ButtonPressed(mouse::Button::Left);
        const RELEASE: mouse::Event = mouse::Event::ButtonReleased(mouse::Button::Left);
        const MOVE: mouse::Event = mouse::Event::CursorMoved {
            position: Point::ORIGIN,
        };
        let bounds = Rectangle {
            x: 900.0,
            y: 100.0,
            width: WIDGET,
            height: WIDGET,
        };
        let view = view(ToneCurve::default(), None);
        let mut is_pressed = false;
        let mut passed_on = |event, at: Option<(f32, f32)>| {
            let cursor = at.map_or(mouse::Cursor::Unavailable, |(x, y)| {
                mouse::Cursor::Available(Point::new(x, y))
            });
            let action =
                view.update(&mut is_pressed, &iced::Event::Mouse(event), bounds, cursor)?;
            match action.into_inner() {
                (Some(Message::State(event)), ..) => Some(event),
                _ => None,
            }
        };
        for event in [MOVE, RELEASE] {
            assert!(passed_on(event, Some((910.0, 110.0))).is_none());
        }
        assert!(passed_on(PRESS, Some((800.0, 110.0))).is_none());
        let pressed = passed_on(PRESS, Some((910.0, 110.0)));
        assert!(matches!(pressed, Some(Event::CurvePressed((10.0, 10.0)))));
        let dragged = passed_on(MOVE, Some((800.0, 50.0)));
        assert!(matches!(
            dragged,
            Some(Event::CurveDragged((-100.0, -50.0)))
        ));
        let released = passed_on(RELEASE, None);
        assert!(matches!(released, Some(Event::CurveReleased(None))));
        assert!(passed_on(MOVE, Some((910.0, 110.0))).is_none());
    }
}
