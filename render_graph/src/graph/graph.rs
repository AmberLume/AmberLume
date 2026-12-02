use crate::context::context::Context;
use crate::feature::feature::Feature;
use crate::resource_scope::image_resource_scope::ImageResourceScope;
use anyhow::Result;
use render::FrameSnapshot;
use rhi::Rhi;

pub struct Graph<R: Rhi> {
    features: Vec<Box<dyn Feature<R>>>,
    image_scope: ImageResourceScope<R>,
}

impl<R: Rhi> Graph<R> {
    pub fn create() -> Self {
        Self {
            features: Vec::new(),
            image_scope: ImageResourceScope::create(),
        }
    }

    pub fn add(&mut self, feature: impl Feature<R> + 'static) {
        self.features.push(Box::new(feature));
    }

    pub fn image_scope(&mut self) -> &mut ImageResourceScope<R> {
        &mut self.image_scope
    }

    pub fn execute(
        &mut self,
        command_buffer: &mut R::CommandBuffer,
        snapshot: &FrameSnapshot,
    ) -> Result<()> {
        let mut context = Context {
            command_buffer,
            image: &self.image_scope,

            snapshot,
        };

        let executed = self
            .features
            .iter_mut()
            .try_for_each(|feature| feature.execute(&mut context));

        self.image_scope.release_images();

        executed
    }

    pub fn destroy(self) {
        for feature in self.features {
            feature.destroy();
        }

        self.image_scope.destroy();
    }
}
