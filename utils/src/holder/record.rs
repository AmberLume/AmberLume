use std::panic::Location;

pub(crate) struct Record {
    pub(crate) label: &'static str,
    pub(crate) location: &'static Location<'static>,
}
