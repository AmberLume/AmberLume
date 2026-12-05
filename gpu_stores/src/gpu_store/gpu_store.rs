use crate::backend::resource_backend::ResourceBackend;
use crate::gpu_store::erasure::Erasure;
use crossbeam_channel::{Receiver, Sender, select, unbounded};
use logger::error;
use resources::ResourceKey;
use resources::ResourceReader;
use std::collections::VecDeque;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};
use stores::{ResourceId, StoreOrder};
use utils::Original;

pub struct GpuStore<B: ResourceBackend> {
    backend: Original<B>,

    frames_in_flight: u32,
    erasures: VecDeque<Erasure>,

    threads: Vec<JoinHandle<()>>,

    stop: Sender<()>,
}

impl<B: ResourceBackend> GpuStore<B> {
    pub fn create(
        frames_in_flight: u32,
        threads: usize,
        reader: Arc<dyn ResourceReader>,
        orders: Receiver<StoreOrder>,
        backend: B,
    ) -> Self {
        let backend = Original::create(backend);

        let (stop, stopped) = unbounded::<()>();

        let threads = (0..threads)
            .map(|_| {
                let backend = backend.duplicate("gpu store thread");
                let reader = reader.clone();
                let orders = orders.clone();
                let stopped = stopped.clone();

                Builder::new()
                    .name("gpu store".into())
                    .spawn(move || {
                        loop {
                            select! {
                                recv(orders) -> order => match order {
                                    Ok(order) => {
                                        let written = reader
                                            .get_resource(ResourceKey::new(order.key))
                                            .and_then(|bytes| backend.write(order.id(), bytes));

                                        match written {
                                            Ok(()) => order.finish(),
                                            Err(error) => error!("Failed to load resource {:016x}: {:#}", order.key, error),
                                        }
                                    }
                                    Err(_) => break,
                                },
                                recv(stopped) -> _ => break,
                            }
                        }
                    })
                    .expect("Failed to spawn a gpu store thread")
            })
            .collect();

        Self {
            backend,

            frames_in_flight,
            erasures: VecDeque::new(),

            threads,

            stop,
        }
    }

    pub fn erase(&mut self, frame: u64, unused: &[ResourceId]) {
        let ready_frame = frame + self.frames_in_flight as u64 - 1;

        self.erasures
            .extend(unused.iter().map(|id| Erasure { id: *id, ready_frame }));
    }

    pub fn get_erased(&mut self, frame: u64) -> Vec<ResourceId> {
        let ready = self
            .erasures
            .partition_point(|erasure| erasure.ready_frame <= frame);

        self.erasures
            .drain(..ready)
            .map(|erasure| {
                self.backend.erase(erasure.id);

                erasure.id
            })
            .collect()
    }

    pub fn destroy(self) {
        drop(self.stop);

        for thread in self.threads {
            thread.join().expect("A gpu store thread panicked");
        }

        self.backend.unwrap().destroy();
    }
}
