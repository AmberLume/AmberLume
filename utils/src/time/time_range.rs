use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub struct TimeRange {
    pub start: Instant,
    pub end: Instant,
}

impl TimeRange {
    pub fn duration(&self) -> Duration {
        self.end.duration_since(self.start)
    }
}
