// src/lib.rs — entry
use wasm_bindgen::prelude::*;

mod app;
mod data_loader;
mod speech;
mod srs;
mod storage;
mod types;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    app::mount();
}
