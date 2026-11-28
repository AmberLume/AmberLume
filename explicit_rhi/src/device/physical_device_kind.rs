#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalDeviceKind {
    Discrete,
    Integrated,
    Virtual,
    Software,
    Other,
}
