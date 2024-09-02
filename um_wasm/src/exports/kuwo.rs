use crate::errors::map_js_error;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsError;

#[wasm_bindgen(js_name=kuwoDecodeEKey)]
pub fn decode_ekey(ekey: &str) -> Result<String, JsError> {
    let ekey = umc_kuwo::des::decode_ekey(ekey, &umc_kuwo::SECRET_KEY).map_err(map_js_error)?;
    Ok(ekey)
}
