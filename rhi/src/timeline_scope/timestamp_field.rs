use bytemuck::{Pod, Zeroable};

#[repr(transparent)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub struct TimestampField {
    pub value: u64,
}

impl TimestampField {
    pub fn offset<T: Pod>(field: impl FnOnce(&T) -> &TimestampField) -> u64 {
        let record = T::zeroed();
        let field = field(&record);

        (field as *const TimestampField as usize - &record as *const T as usize) as u64
    }
}
