//! Native shell bindings: generated Crux control/view types and direct PCM input.
use crux_core::bridge::BincodeFfiFormat;

use crate::shell::ShellCore;

#[derive(Default)]
pub struct CoreFfi(ShellCore);

#[boltffi::export]
impl CoreFfi {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&self, data: &[u8]) -> Vec<u8> {
        self.0
            .update::<BincodeFfiFormat>(data)
            .expect("shell must send a valid serialized Event")
    }

    pub fn view(&self) -> Vec<u8> {
        self.0
            .view::<BincodeFfiFormat>()
            .expect("view model must serialize")
    }

    /// Empty if this batch did not change the view.
    pub fn audio(&self, sample_rate: u32, samples: Vec<f32>) -> Vec<u8> {
        self.0
            .audio::<BincodeFfiFormat>(sample_rate, samples)
            .expect("view model must serialize")
            .unwrap_or_default()
    }
}
