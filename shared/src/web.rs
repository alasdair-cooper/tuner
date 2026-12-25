//! Browser shell bindings: JSON control/view messages and direct float PCM input.
use crux_core::bridge::JsonFfiFormat;
use wasm_bindgen::prelude::*;

use crate::shell::ShellCore;

#[wasm_bindgen]
pub struct WebCore(ShellCore);

#[wasm_bindgen]
impl WebCore {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self(ShellCore::default())
    }

    pub fn update(&self, event: &str) -> Result<String, JsError> {
        String::from_utf8(self.0.update::<JsonFfiFormat>(event.as_bytes())?).map_err(JsError::from)
    }

    pub fn view(&self) -> Result<String, JsError> {
        String::from_utf8(self.0.view::<JsonFfiFormat>()?).map_err(JsError::from)
    }

    pub fn audio(&self, sample_rate: u32, samples: Vec<f32>) -> Result<Option<String>, JsError> {
        Ok(self
            .0
            .audio::<JsonFfiFormat>(sample_rate, samples)?
            .map(String::from_utf8)
            .transpose()?)
    }
}
