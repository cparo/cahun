//! A drawing of nothing, for widgets that only listen to the pointer or the keyboard.

use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, wgpu};

/// Nothing.
#[derive(Debug)]
pub struct Unseen;

/// What is kept for it, which is nothing either.
#[derive(Debug)]
pub struct UnseenPipeline;

impl shader::Primitive for Unseen {
    type Pipeline = UnseenPipeline;

    fn prepare(
        &self,
        _pipeline: &mut UnseenPipeline,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &Viewport,
    ) {
    }

    fn draw(&self, _pipeline: &UnseenPipeline, _pass: &mut wgpu::RenderPass<'_>) -> bool {
        true
    }
}

impl shader::Pipeline for UnseenPipeline {
    fn new(_device: &wgpu::Device, _queue: &wgpu::Queue, _format: wgpu::TextureFormat) -> Self {
        Self
    }
}
