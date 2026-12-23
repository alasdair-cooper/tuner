//! Serialized Crux bridge exposed to native shells by BoltFFI.
use crux_core::{
    Core,
    bridge::{Bridge, EffectId},
};

use crate::Tuner;

pub struct CoreFfi {
    core: Bridge<Tuner>,
}

impl Default for CoreFfi {
    fn default() -> Self {
        Self::new()
    }
}

#[boltffi::export]
impl CoreFfi {
    pub fn new() -> Self {
        Self {
            core: Bridge::new(Core::new()),
        }
    }

    pub fn update(&self, data: &[u8]) -> Vec<u8> {
        let mut effects = Vec::new();
        self.core
            .update(data, &mut effects)
            .expect("shell must send a valid serialized Event");
        effects
    }

    pub fn resolve(&self, id: u32, data: &[u8]) -> Vec<u8> {
        let mut effects = Vec::new();
        self.core
            .resolve(EffectId(id), data, &mut effects)
            .expect("shell must resolve a pending effect with a valid response");
        effects
    }

    pub fn view(&self) -> Vec<u8> {
        let mut view = Vec::new();
        self.core
            .view(&mut view)
            .expect("view model must serialize");
        view
    }
}
