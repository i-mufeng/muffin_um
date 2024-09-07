mod errors;
pub mod exports;
mod utils;

use utils::set_panic_hook;
use wasm_bindgen::prelude::*;

/// Init panic hook
#[wasm_bindgen]
pub fn init() {
    set_panic_hook();
}
