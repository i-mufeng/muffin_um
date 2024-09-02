use anyhow::Result;
use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose as Base64Engine, GeneralPurposeConfig};
use base64::prelude::*;

mod constants;
mod core;
mod helper;
use core::{KuwoDes, Mode};

/// Don't add padding when encoding, and require no padding when decoding.
const B64: Base64Engine = Base64Engine::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Decrypt string content
pub fn decrypt_ksing(data: &str, key: &[u8; 8]) -> Result<String> {
    let mut decoded = B64.decode(data)?;

    let des = KuwoDes::new(key, Mode::Decrypt);
    des.transform(&mut decoded[..])?;

    let result = String::from_utf8_lossy(&decoded[..])
        .trim_end_matches('\x00')
        .to_string();

    Ok(result)
}

pub fn encrypt_ksing<T: AsRef<[u8]>>(data: T, key: &[u8; 8]) -> Result<String> {
    let mut data = Vec::from(data.as_ref());
    let padded_len = ((data.len() + 7) / 8) * 8;
    data.resize(padded_len, 0u8);

    let des = KuwoDes::new(key, Mode::Encrypt);
    des.transform(&mut data[..])?;
    Ok(B64.encode(data))
}

pub fn decode_ekey<T: AsRef<[u8]>>(data: &str, key: &[u8; 8]) -> Result<String> {
    let decoded = decrypt_ksing(data, key)?;
    Ok(decoded[16..].to_string())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_ksing_decode() {
        let expected = "hello world";
        let decoded =
            decrypt_ksing("tx5ct5ilzeLs7pN1C4RI6w==", b"12345678").expect("decrypt failed");
        assert_eq!(decoded, expected);
    }
}
