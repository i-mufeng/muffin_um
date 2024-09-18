use umc_kgm::{header::Header, Decipher};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsError;

/// KuGou KGM file decipher.
#[wasm_bindgen(js_name=KuGou)]
pub struct JsKuGou(Decipher);

#[wasm_bindgen(js_class = KuGou)]
impl JsKuGou {
    /// Parse the KuGou header (0x400 bytes)
    pub fn from_header(header: &[u8]) -> Result<JsKuGou, JsError> {
        let header = Header::from_buffer(header).map_err(JsError::from)?;
        let decipher = Decipher::new(&header).map_err(JsError::from)?;

        Ok(JsKuGou(decipher))
    }

    /// Decrypt a buffer.
    pub fn decrypt(&self, buffer: &mut [u8], offset: usize) {
        self.0.decrypt(buffer, offset)
    }
}
