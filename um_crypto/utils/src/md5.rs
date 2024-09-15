use md5::{Digest, Md5};

pub fn md5<T: AsRef<[u8]>>(buffer: T) -> [u8; 16] {
    Md5::digest(buffer).into()
}
