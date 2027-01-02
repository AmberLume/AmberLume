use crate::context::feature_context::FeatureContext;
use crate::feature::feature::Feature;
use crate::graph::graph_settings::GraphSettings;
use crate::graph::image_counts::ImageCounts;
use crate::resource_scope::buffer_slice_scope::BufferSliceScope;
use crate::resource_scope::image_scope::ImageScope;
use crate::resource_scope::readback_scope::ReadbackScope;
use anyhow::Result;
use metric_store::{MetricNode, MetricScope};
use rhi::{Buffer, BufferAccess, BufferError, Rhi, TimelineScope};
use utils::{Original, Stopwatch};

pub struct Graph<R: Rhi, S> {
    features: Vec<Box<dyn Feature<R, S>>>,
    
    image_scope: ImageScope<R>,
    buffer_slice_scope: BufferSliceScope<R>,
}

impl<R: Rhi, S> Graph<R, S> {
    pub fn create(
        device: &Original<R::Device>,
        bindless: &Original<R::Bindless>,
        frames_in_flight: u32,
        settings: GraphSettings,
        images: ImageCounts,
    ) -> Result<Self, BufferError> {
        Ok(Self {
            features: Vec::new(),

            image_scope: ImageScope::create(
                device.duplicate("image scope"),
                bindless.duplicate("image scope"),
                images,
            ),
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
        readback_scope: &mut ReadbackScope<R>,
        timeline_scope: &mut R::TimelineScope,
        metric_scope: &mut MetricScope<'_>,
    ) -> Result<()> {
        timeline_scope.reset(command_buffer);

        let gpu_to_cpu_buffer = self.buffer_slice_scope.gpu_to_cpu_heap.buffer();
        gpu_to_cpu_buffer.fill(command_buffer, 0, gpu_to_cpu_buffer.size(), 0);

        let executed = self.features.iter_mut().try_for_each(|feature| {
            let mut context = FeatureContext {
                command_buffer: &mut *command_buffer,

                image_scope: &self.image_scope,
                buffer_slice_scope: &self.buffer_slice_scope,
                readback_scope: &mut *readback_scope,
                timeline_scope: &mut *timeline_scope,

                snapshot,

                metric_scope: metric_scope.open_scope(feature.name()),
            };

            let stopwatch = Stopwatch::start();
            let executed = feature.execute(&mut context);
            let execute = stopwatch.stop();

            context.metric_scope.push(MetricNode::Measurement {
                name: "execute".into(),
                range: execute,
            });

            executed
        });

        timeline_scope.copy(command_buffer);

        gpu_to_cpu_buffer.access(command_buffer, 0, gpu_to_cpu_buffer.size(), BufferAccess::HostRead);

        self.image_scope.release();

        self.buffer_slice_scope.cpu_to_gpu_heap.write_metrics(&mut metric_scope.open_scope("cpu to gpu heap"));
        self.buffer_slice_scope.gpu_only_heap.write_metrics(&mut metric_scope.open_scope("gpu only heap"));
        self.buffer_slice_scope.gpu_to_cpu_heap.write_metrics(&mut metric_scope.open_scope("gpu to cpu heap"));

        metric_scope.open_scope("timeline scope").push(MetricNode::Count {
            name: "free".into(),
            value: timeline_scope.free(),
        });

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
