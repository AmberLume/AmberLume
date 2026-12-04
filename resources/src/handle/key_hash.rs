use blake3::hash;

pub fn key_hash(name: &str) -> u64 {
    let digest = hash(name.as_bytes());

    let mut bytes = [0; 8];

    bytes.copy_from_slice(&digest.as_bytes()[..8]);

    u64::from_le_bytes(bytes)
}
