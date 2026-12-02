use math::Extent2D;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSize {
    Target { pow: u32 },
    Absolute { extent: Extent2D },
}

impl ImageSize {
    pub(crate) fn resolve(self, target_size: Extent2D) -> Extent2D {
        match self {
            ImageSize::Target { pow } => Extent2D {
                width: (target_size.width >> pow).max(1),
                height: (target_size.height >> pow).max(1),
            },
            ImageSize::Absolute { extent } => extent,
        }
    }
}
