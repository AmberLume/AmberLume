use resources::FileReader;
use gpu::SurfaceProvider;
use std::sync::Arc;

pub struct Providers {
    pub file_reader: Arc<dyn FileReader>,
    pub surface_provider: Arc<dyn SurfaceProvider>,
}
