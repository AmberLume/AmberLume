use bytemuck::{cast_slice, Pod};

pub fn chunk<T: Pod>(bytes: &[u8], offset: u32, count: u32) -> &[T] {
    cast_slice(&bytes[offset as usize..][..count as usize * size_of::<T>()])
}
