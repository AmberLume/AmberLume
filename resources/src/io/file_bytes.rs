pub trait FileBytes: Send + Sync {
    fn bytes(&self) -> &[u8];
}
