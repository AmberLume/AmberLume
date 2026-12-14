use crate::context::context::Context;
use crate::feature::feature::Feature;
use crate::graph::graph_settings::GraphSettings;
use crate::resource_scope::buffer_slice_scope::BufferSliceScope;
use crate::resource_scope::image_scope::ImageScope;
use anyhow::Result;
use rhi::{BufferError, Rhi};
use utils::Original;

pub struct Graph<R: Rhi, S> {
    features: Vec<Box<dyn Feature<R, S>>>,
    
    image_scope: ImageScope<R>,
    buffer_slice_scope: BufferSliceScope<R>,
}

impl<R: Rhi, S> Graph<R, S> {
    pub fn create(
        device: &Original<R::Device>,
        frames_in_flight: u32,
        settings: GraphSettings,
    ) -> Result<Self, BufferError> {
        Ok(Self {
            features: Vec::new(),
            
            image_scope: ImageScope::create(device.duplicate("image scope")),
            buffer_slice_scope: BufferSliceScope::create(device, frames_in_flight, settings)?,
        })
    }

    pub fn add(&mut self, feature: impl Feature<R, S> + 'static) {
        self.features.push(Box::new(feature));
    }

    pub fn image_scope(&mut self) -> &mut ImageScope<R> {
        &mut self.image_scope
    }

    pub fn buffer_slice_scope(&mut self) -> &mut BufferSliceScope<R> {
        &mut self.buffer_slice_scope
    }

    pub fn execute(
        &mut self,
        command_buffer: &mut R::CommandBuffer,
        snapshot: &S,
    ) -> Result<()> {
        let mut context = Context {
            command_buffer,
            
            image_scope: &self.image_scope,
            buffer_slice_scope: &self.buffer_slice_scope,

            snapshot,
        };

        let executed = self
            .features
            .iter_mut()
            .try_for_each(|feature| feature.execute(&mut context));

        self.image_scope.release();

        executed
    }

    pub fn destroy(self) {
        for feature in self.features {
            feature.destroy();
        }

        self.image_scope.destroy();
        self.buffer_slice_scope.destroy();
    }
}
