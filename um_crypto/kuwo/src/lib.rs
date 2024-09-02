pub mod des;
use thiserror::Error;

/// Commonly used secret key for Kuwo services.
pub const SECRET_KEY: [u8; 8] = *b"ylzsxkwm";

#[derive(Error, Debug)]
pub enum KuwoCryptoError {
    #[error("Invalid DES data size (expected: {0} mod 8 == 0)")]
    InvalidDesDataSize(usize),
}
