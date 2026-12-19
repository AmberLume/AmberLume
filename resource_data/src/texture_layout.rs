use crate::texture_description::TextureDescription;
use crate::texture_format::TextureFormat;
use bytemuck::{bytes_of, pod_read_unaligned};
use bytes::Bytes;

pub struct TextureLayout {
    pub description: TextureDescription,

    pub mips: Bytes,
}

impl TextureLayout {
    pub fn pack(width: u32, height: u32, format: TextureFormat, mips: &[&[u8]]) -> Self {
        let description = TextureDescription {
            width,
            height,
            mip_count: mips.len() as u32,
            format,
        };

        for (index, &mip) in mips.iter().enumerate() {
            assert_eq!(
                mip.len(),
                Self::mip_size(&description, index as u32),
                "Mip {} of a {}x{} texture has a wrong size",
                index,
                width,
                height
            );
        }

        let mips = Bytes::from(mips.concat());

        Self { description, mips }
    }

    pub fn read(bytes: Bytes) -> Self {
        let description = pod_read_unaligned::<TextureDescription>(&bytes[..size_of::<TextureDescription>()]);
        let mips = bytes.slice(size_of::<TextureDescription>()..);

        Self { description, mips }
    }

    pub fn to_bytes(&self) -> Bytes {
        Bytes::from([bytes_of(&self.description), &self.mips].concat())
    }

    pub fn mip(&self, index: u32) -> Bytes {
        let offset = (0..index)
            .map(|index| Self::mip_size(&self.description, index))
            .sum::<usize>();

        self.mips.slice(offset..offset + Self::mip_size(&self.description, index))
    }

    fn mip_size(description: &TextureDescription, index: u32) -> usize {
        description
            .format
            .size((description.width >> index).max(1), (description.height >> index).max(1))
    }
}
