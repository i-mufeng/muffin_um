pub mod header;
mod pc_db_decrypt;
pub mod v2;
pub mod v3;

pub use pc_db_decrypt::decrypt_db;

use crate::header::Header;
use crate::v2::DecipherV2;
use crate::v3::DecipherV3;
use thiserror::Error;

use block_padding::UnpadError;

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

    #[error("Failed decrypt kugou db data: {0}")]
    DecryptKugouDbError(UnpadError),

    #[error("Invalid database size: {0}")]
    InvalidDatabaseSize(usize),

    #[error("Failed to decrypt page 1 (invalid header)")]
    DecryptPage1Failed,

    #[error("Database does not seem valid")]
    InvalidPage1Header,
}

pub enum Decipher {
    V2(DecipherV2),
    V3(DecipherV3),
}

impl Decipher {
    pub fn new(header: &Header) -> Result<Self, KugouError> {
        let slot_key: &[u8] = match header.key_slot {
            1 => b"l,/'",
            slot => Err(KugouError::UnsupportedKeySlot(slot))?,
        };

        let decipher = match header.crypto_version {
            2 => Decipher::V2(DecipherV2::new(header, slot_key)?),
            3 => Decipher::V3(DecipherV3::new(header, slot_key)?),
            version => Err(KugouError::UnsupportedCipherVersion(version))?,
        };

        let mut test_data = header.decrypt_test_data;
        decipher.decrypt(&mut test_data, 0);
        if test_data != header.get_challenge_data() {
            Err(KugouError::SelfTestFailed)?;
        }

        Ok(decipher)
    }

    pub fn decrypt<T: AsMut<[u8]> + ?Sized>(&self, buffer: &mut T, offset: usize) {
        match self {
            Decipher::V2(decipher) => decipher.decrypt(buffer, offset),
            Decipher::V3(decipher) => decipher.decrypt(buffer, offset),
        }
    }
}
