use crate::v2_rc4::hash::hash;
use crate::v2_rc4::rc4::RC4;
use crate::v2_rc4::segment_key::get_segment_key;
use std::cmp::min;

const FIRST_SEGMENT_SIZE: usize = 0x0080;
const OTHER_SEGMENT_SIZE: usize = 0x1400;
const RC4_STREAM_CACHE_SIZE: usize = OTHER_SEGMENT_SIZE + 512;

#[derive(Debug, Clone)]
pub struct QMC2RC4 {
    hash: f64,
    key: Box<[u8]>,
    key_stream: [u8; RC4_STREAM_CACHE_SIZE],
}

impl QMC2RC4 {
    pub fn new(key: &[u8]) -> Self {
        let mut rc4 = RC4::new(key);
        let mut key_stream = [0u8; RC4_STREAM_CACHE_SIZE];
        rc4.derive(&mut key_stream);

        Self {
            hash: hash(key),
            key: key.into(),
            key_stream,
        }
    }

    fn transform_first_segment(&mut self, offset: usize, dst: &mut [u8]) {
        let n = self.key.len();

        for (value, offset) in dst.iter_mut().zip(offset..) {
            let idx = get_segment_key(offset as u64, self.key[offset % n], self.hash);
            *value ^= self.key[idx % n];
        }
    }

    fn transform_other_segment(&mut self, offset: usize, data: &mut [u8]) {
        let n = self.key.len();

        let id = offset / OTHER_SEGMENT_SIZE;
        let block_offset = offset % OTHER_SEGMENT_SIZE;

        let skip = get_segment_key(id as u64, self.key[block_offset % n], self.hash);

        debug_assert!(data.len() <= OTHER_SEGMENT_SIZE - block_offset);
        let key_stream = self.key_stream.iter().skip(skip + block_offset);
        for (datum, &key) in data.iter_mut().zip(key_stream) {
            *datum ^= key;
        }
    }

    pub fn transform(&mut self, start_offset: usize, data: &mut [u8]) {
        let mut offset = start_offset;
        let mut buffer = data;
        if offset < FIRST_SEGMENT_SIZE {
            let n = min(FIRST_SEGMENT_SIZE - offset, buffer.len());
            let (block, rest) = buffer.split_at_mut(n);
            buffer = rest;
            self.transform_first_segment(offset, block);
            offset += n;
        }

        match offset % OTHER_SEGMENT_SIZE {
            0 => {} // we are already in the boundary, nothing to do.
            excess => {
                let n = min(OTHER_SEGMENT_SIZE - excess, buffer.len());
                let (block, rest) = buffer.split_at_mut(n);
                buffer = rest;
                self.transform_other_segment(offset, block);
                offset += n;
            }
        };

        while !buffer.is_empty() {
            let n = min(OTHER_SEGMENT_SIZE, buffer.len());
            let (block, rest) = buffer.split_at_mut(n);
            buffer = rest;
            self.transform_other_segment(offset, block);
            offset += n;
        }
    }
}

// TODO: Add tests here
