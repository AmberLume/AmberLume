use blake3::hash;
use resource_data::resource_key::ResourceKey;
use std::path::Path;

pub fn resource_key(path: &Path) -> ResourceKey {
    let unix_path = path.to_str().unwrap().replace('\\', "/");

    let digest = hash(unix_path.as_bytes());

    let mut bytes = [0; 8];

    bytes.copy_from_slice(&digest.as_bytes()[..8]);

    ResourceKey::new(u64::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::resource_key;
    use std::path::Path;

    #[test]
    fn the_key_is_the_first_eight_bytes_of_blake3_in_little_endian() {
        assert_eq!(resource_key(Path::new("assets/boxes/box_red.MESH")).value, 0xe78a44aace248915);
    }

    #[test]
    fn a_path_with_backslashes_gives_the_same_key() {
        assert_eq!(
            resource_key(Path::new("assets\\boxes\\box_red.MESH")),
            resource_key(Path::new("assets/boxes/box_red.MESH")),
        );
    }
}
