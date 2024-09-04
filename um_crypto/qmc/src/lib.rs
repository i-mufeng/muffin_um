use thiserror::Error;

pub mod v1;
pub mod v2_map;
pub mod v2_rc4;

#[derive(Error, Debug)]
pub enum QmcCryptoError {
    #[error("QMC V2/Map Cipher: Key is empty")]
    QMCV2MapKeyEmpty,
}
