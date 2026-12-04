use resources::key_hash;

#[test]
fn the_key_is_the_first_eight_bytes_of_blake3_in_little_endian() {
    assert_eq!(key_hash("assets/boxes/box_red.MESH"), 0xe78a44aace248915);
}
