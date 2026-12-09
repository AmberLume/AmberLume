#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferUsage {
    pub storage: bool,
    pub index: bool,
    pub indirect: bool,
    pub copy_source: bool,
    pub copy_destination: bool,
}
