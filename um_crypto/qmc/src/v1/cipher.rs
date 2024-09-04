const V1_OFFSET_BOUNDARY: usize = 0x7FFF;

pub const V1_KEY_SIZE: usize = 128;

#[inline]
pub fn qmc1_transform(key: &[u8; V1_KEY_SIZE], value: u8, offset: usize) -> u8 {
    let offset = match offset {
        0..V1_OFFSET_BOUNDARY => offset,
        V1_OFFSET_BOUNDARY => V1_OFFSET_BOUNDARY,
        offset => offset % V1_OFFSET_BOUNDARY,
    };

    value ^ key[offset % V1_KEY_SIZE]
}
