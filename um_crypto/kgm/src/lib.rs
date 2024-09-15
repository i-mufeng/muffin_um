pub mod header;
pub mod v2;
mod v3;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KugouError {
    #[error("Header too small, need at least {0} bytes.")]
    HeaderTooSmall(usize),

    #[error("Unsupported key slot: {0}")]
    UnsupportedKeySlot(u32),

    #[error("Unsupported cipher version: {0}")]
    UnsupportedCipherVersion(u32),

    #[error("Not KGM File (magic mismatch)")]
    NotKGMFile,

    #[error("Unsupported cipher (self-test failed)")]
    SelfTestFailed,
}

pub trait Decipher {
    fn decrypt(&self, buffer: &mut [u8], offset: usize);
}
