use umc_kgm::{header::Header, Decipher};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsError;

/// KuGou KGM file header.
#[wasm_bindgen(js_name=KuGouHeader)]
pub struct JsKuGouHeader(Header);

#[wasm_bindgen(js_class = KuGouHeader)]
impl JsKuGouHeader {
    /// Parse the KuGou header (0x400 bytes)
    pub fn parse(header: &[u8]) -> Result<JsKuGouHeader, JsError> {
        Ok(JsKuGouHeader(
            Header::from_buffer(header).map_err(JsError::from)?,
        ))
    }
}

/// KuGou KGM file decipher.
#[wasm_bindgen(js_name=KuGouDecipher)]
pub struct JsKuGouDecipher(Decipher);

#[wasm_bindgen(js_class=KuGouDecipher)]
impl JsKuGouDecipher {
    /// Create an instance of cipher (decipher) for decryption
    #[wasm_bindgen(constructor)]
    pub fn new(header: &JsKuGouHeader) -> Result<JsKuGouDecipher, JsError> {
        Ok(JsKuGouDecipher(
            Decipher::new(&header.0).map_err(JsError::from)?,
        ))
    }

    /// Decrypt a buffer.
    pub fn decrypt(&self, buffer: &mut [u8], offset: usize) {
        self.0.decrypt(buffer, offset)
    }
}
