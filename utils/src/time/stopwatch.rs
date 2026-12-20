use crate::time::time_range::TimeRange;
use std::time::Instant;

pub struct Stopwatch {
    start: Instant,
}

impl Stopwatch {
    pub fn start() -> Self {
        let start = Instant::now();

        Self { start }
    }

    pub fn stop(self) -> TimeRange {
        let end = Instant::now();

        TimeRange {
            start: self.start,
            end,
        }
    }
}
