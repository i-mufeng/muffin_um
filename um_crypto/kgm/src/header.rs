use crate::v2::DecipherV2;
use crate::v3::DecipherV3;
use crate::{Decipher, KugouError};
use byteorder::{ByteOrder, LE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub magic: [u8; 0x10],
    pub offset_to_data: usize,
    pub crypto_version: u32,
    pub key_slot: u32,
    pub decrypt_test_data: [u8; 0x10],
    pub file_key: [u8; 0x10],

    challenge_data: [u8; 0x10],
}

impl Header {
    pub fn from_buffer<T>(buffer: T) -> Result<Self, KugouError>
    where
        T: AsRef<[u8]>,
    {
        let buffer = buffer.as_ref();
        if buffer.len() < 0x3c {
            Err(KugouError::HeaderTooSmall(0x3c))?;
        }

        let mut magic = [0u8; 0x10];
        magic.copy_from_slice(&buffer[..0x10]);
        let challenge_data = get_challenge_data(&magic)?;

        let offset_to_data = LE::read_u32(&buffer[0x10..0x14]) as usize;
        let crypto_version = LE::read_u32(&buffer[0x14..0x18]);
        let key_slot = LE::read_u32(&buffer[0x18..0x1C]);
        let mut decrypt_test_data = [0u8; 0x10];
        decrypt_test_data.copy_from_slice(&buffer[0x1c..0x2c]);
        let mut file_key = [0u8; 0x10];
        file_key.copy_from_slice(&buffer[0x2c..0x3c]);

        Ok(Self {
            magic,
            offset_to_data,
            crypto_version,
            key_slot,
            decrypt_test_data,
            file_key,
            challenge_data,
        })
    }

    pub fn make_decipher(&self) -> Result<Box<dyn Decipher>, KugouError> {
        let slot_key: &[u8] = match self.key_slot {
            1 => b"l,/'",
            slot => Err(KugouError::UnsupportedKeySlot(slot))?,
        };

        let decipher: Box<dyn Decipher> = match self.crypto_version {
            2 => Box::from(DecipherV2::new(self, slot_key)?),
            3 => Box::from(DecipherV3::new(self, slot_key)?),
            version => Err(KugouError::UnsupportedCipherVersion(version))?,
        };

        let mut test_data = self.decrypt_test_data;
        decipher.decrypt(&mut test_data, 0);
        if self.challenge_data != test_data {
            Err(KugouError::SelfTestFailed)?;
        }

        Ok(decipher)
    }
}

fn get_challenge_data(magic_header: &[u8; 0x10]) -> Result<[u8; 0x10], KugouError> {
    match magic_header {
        &KGM_HEADER => Ok(KGM_TEST_DATA),
        &VPR_HEADER => Ok(VPR_TEST_DATA),
        _ => Err(KugouError::NotKGMFile)?,
    }
}

pub const KGM_HEADER: [u8; 16] = [
    0x7C, 0xD5, 0x32, 0xEB, 0x86, 0x02, 0x7F, 0x4B, 0xA8, 0xAF, 0xA6, 0x8E, 0x0F, 0xFF, 0x99, 0x14,
];

pub const KGM_TEST_DATA: [u8; 16] = [
    0x38, 0x85, 0xED, 0x92, 0x79, 0x5F, 0xF8, 0x4C, 0xB3, 0x03, 0x61, 0x41, 0x16, 0xA0, 0x1D, 0x47,
];

pub const VPR_HEADER: [u8; 16] = [
    0x05, 0x28, 0xBC, 0x96, 0xE9, 0xE4, 0x5A, 0x43, 0x91, 0xAA, 0xBD, 0xD0, 0x7A, 0xF5, 0x36, 0x31,
];

pub const VPR_TEST_DATA: [u8; 16] = [
    0x1D, 0x5A, 0x05, 0x34, 0x0C, 0x41, 0x8D, 0x42, 0x9C, 0x83, 0x92, 0x6C, 0xAE, 0x16, 0xFE, 0x56,
];
