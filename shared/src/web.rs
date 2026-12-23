//! JSON Crux bridge exposed to the browser through WebAssembly.
use crux_core::{
    Core,
    bridge::{Bridge, JsonFfiFormat},
};
use wasm_bindgen::prelude::*;

use crate::Tuner;

#[wasm_bindgen]
pub struct WebCore(Bridge<Tuner, JsonFfiFormat>);

#[wasm_bindgen]
impl WebCore {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self(Bridge::new(Core::new()))
    }

    pub fn update(&self, event: &str) -> Result<String, JsError> {
        let mut effects = Vec::new();
        self.0.update(event.as_bytes(), &mut effects)?;
        String::from_utf8(effects).map_err(JsError::from)
    }

    pub fn view(&self) -> Result<String, JsError> {
        let mut view = Vec::new();
        self.0.view(&mut view)?;
        String::from_utf8(view).map_err(JsError::from)
    }
}
