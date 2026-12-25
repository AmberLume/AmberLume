use std::borrow::Cow;
use utils::TimeRange;

pub enum MetricNode {
    Container {
        name: Cow<'static, str>,
        children: Vec<MetricNode>,
    },
    Measurement {
        name: Cow<'static, str>,
        range: TimeRange,
    },
    Count {
        name: Cow<'static, str>,
        value: u32,
    },
    Number {
        name: Cow<'static, str>,
        value: f32,
    },
    Boolean {
        name: Cow<'static, str>,
        value: bool,
    },
    Bytes {
        name: Cow<'static, str>,
        value: u64,
    },
    Timestamp {
        name: Cow<'static, str>,
        value: f64,
    },
}
