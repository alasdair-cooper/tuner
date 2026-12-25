//! Both shells exchange small serialized control/view messages, but pass microphone PCM
//! directly through their native bindings rather than encoding it as JSON or bincode.
use crux_core::{Core, bridge::FfiFormat};

use crate::{Event, Tuner};

#[derive(Default)]
pub(crate) struct ShellCore(Core<Tuner>);

impl ShellCore {
    pub(crate) fn view<F: FfiFormat>(&self) -> Result<Vec<u8>, F::Error> {
        let mut bytes = Vec::new();
        F::serialize(&mut bytes, &self.0.view())?;
        Ok(bytes)
    }

    pub(crate) fn update<F: FfiFormat>(&self, bytes: &[u8]) -> Result<Vec<u8>, F::Error> {
        self.0.process_event(F::deserialize(bytes)?);
        self.view::<F>()
    }

    pub(crate) fn audio<F: FfiFormat>(
        &self,
        sample_rate: u32,
        samples: Vec<f32>,
    ) -> Result<Option<Vec<u8>>, F::Error> {
        let effects = self.0.process_event(Event::Audio {
            sample_rate,
            samples,
        });
        if effects.is_empty() {
            Ok(None)
        } else {
            self.view::<F>().map(Some)
        }
    }
}
