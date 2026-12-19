use resource_data::texture_format::TextureFormat;
use resource_data::texture_layout::TextureLayout;

#[test]
fn packed_texture_gives_every_mip_by_its_index() {
    let mips = [vec![1; 64], vec![2; 16], vec![3; 16], vec![4; 16]];
    let slices = mips.iter().map(Vec::as_slice).collect::<Vec<_>>();

    let layout = TextureLayout::pack(8, 8, TextureFormat::BC7_SRGB, &slices);

    assert_eq!(layout.description.width, 8);
    assert_eq!(layout.description.height, 8);
    assert_eq!(layout.description.mip_count, 4);
    assert_eq!(layout.description.format, TextureFormat::BC7_SRGB);

    for (index, mip) in mips.iter().enumerate() {
        assert_eq!(layout.mip(index as u32), mip.as_slice());
    }
}

#[test]
fn bytes_of_a_texture_are_its_description_with_the_mips_right_behind_it() {
    let bytes = TextureLayout::pack(8, 8, TextureFormat::BC7_UNORM, &[&[1; 64][..], &[2; 16][..]]).to_bytes();

    assert_eq!(bytes.len(), 16 + 64 + 16);
    assert_eq!(bytes[16..80], [1; 64]);
    assert_eq!(bytes[80..96], [2; 16]);
}

#[test]
fn texture_read_from_its_bytes_is_the_same_texture() {
    let pixels = [5; 9];

    let bytes = TextureLayout::pack(3, 3, TextureFormat::R8_UNORM, &[&pixels[..]]).to_bytes();
    let layout = TextureLayout::read(bytes);

    assert_eq!(layout.description.width, 3);
    assert_eq!(layout.description.height, 3);
    assert_eq!(layout.description.mip_count, 1);
    assert_eq!(layout.description.format, TextureFormat::R8_UNORM);
    assert_eq!(layout.mip(0), pixels[..]);
}

#[test]
#[should_panic(expected = "has a wrong size")]
fn mip_of_a_wrong_size_is_refused() {
    TextureLayout::pack(4, 4, TextureFormat::R8_UNORM, &[&[0; 15][..]]);
}
