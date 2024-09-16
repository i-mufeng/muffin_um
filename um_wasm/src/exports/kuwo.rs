use crate::errors::map_js_error;
use crate::exports::qmc::JsQMC2;
use umc_kuwo::kwm_v1::CipherV1;
use umc_kuwo::{Decipher, Header};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsError;

/// Kuwo KWM file header.
#[wasm_bindgen(js_name=KuwoHeader)]
pub struct JsKuwoHeader(Header);

#[wasm_bindgen(js_class = KuwoHeader)]
impl JsKuwoHeader {
    /// Parse the KuWo header (0x400 bytes)
    pub fn parse(header: &[u8]) -> Result<JsKuwoHeader, JsError> {
        let hdr = Header::from_bytes(header).map_err(map_js_error)?;
        Ok(JsKuwoHeader(hdr))
    }

    /// Get quality id (used for Android Kuwo APP),
    ///   that can be then used to extract ekey from mmkv db.
    #[wasm_bindgen(getter, js_name=qualityId)]
    pub fn quality_id(&self) -> u32 {
        self.0.get_quality_id()
    }

    /// Create an instance of cipher (decipher) for decryption
    #[wasm_bindgen(js_name=makeDecipher)]
    pub fn make_decipher(&self, ekey: Option<String>) -> Result<JsCipher, JsError> {
        let cipher = Decipher::new(&self.0, ekey).map_err(map_js_error)?;
        Ok(JsCipher(cipher))
    }
}

/// Create a decipher instance for "BoDian Music".
#[wasm_bindgen(js_name=kuwoBodianCipherFactory)]
pub fn js_kuwo_bodian_cipher_factory(ekey: &str) -> Result<JsQMC2, JsError> {
    let ekey = umc_kuwo::des::decode_ekey(ekey, &umc_kuwo::SECRET_KEY).map_err(map_js_error)?;
    JsQMC2::new(ekey.as_str())
}

/// Kuwo KWM v1
#[wasm_bindgen(js_name=KWMCipherV1)]
pub struct JsCipherV1(CipherV1);

#[wasm_bindgen(js_class=KWMCipherV1)]
impl JsCipherV1 {
    /// Create a decipher instance for "Kuwo KWM v1".
    pub fn decrypt(&self, buffer: &mut [u8], offset: usize) {
        self.0.decrypt(buffer, offset)
    }
}

/// Create a decipher instance for "Kuwo KWM v2".
#[wasm_bindgen(js_name=kuwoV2CipherFactory)]
pub fn js_kuwo_v2_cipher_factory(ekey: &str) -> Result<JsQMC2, JsError> {
    JsQMC2::new(ekey)
}

/// Common V1/V2 wrapper interface, derived from `KuwoHeader.makeCipher`
#[wasm_bindgen(js_name=KWMCipher)]
pub struct JsCipher(Decipher);

#[wasm_bindgen(js_class=KWMCipher)]
impl JsCipher {
    /// Decrypt buffer at given offset.
    pub fn decrypt(&self, buffer: &mut [u8], offset: usize) {
        self.0.decrypt(buffer, offset)
    }
}
