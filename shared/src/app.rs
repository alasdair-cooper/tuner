use crux_core::{
    App, Command,
    macros::effect,
    render::{RenderOperation, render},
};
use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::audio::Analyser;

#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Instrument {
    #[default]
    Violin,
    Viola,
    Cello,
    Bass,
}

#[derive(Clone, Copy)]
struct OpenString {
    note: &'static str,
    midi: u8,
}

impl OpenString {
    fn hz(self) -> f32 {
        A4_HZ * 2_f32.powf((f32::from(self.midi) - 69.0) / 12.0)
    }
}

pub const A4_HZ: f32 = 440.0;

impl Instrument {
    fn strings(self) -> [OpenString; 4] {
        let strings = match self {
            Self::Violin => [("G3", 55), ("D4", 62), ("A4", 69), ("E5", 76)],
            Self::Viola => [("C3", 48), ("G3", 55), ("D4", 62), ("A4", 69)],
            Self::Cello => [("C2", 36), ("G2", 43), ("D3", 50), ("A3", 57)],
            Self::Bass => [("E1", 28), ("A1", 33), ("D2", 38), ("G2", 43)],
        };
        strings.map(|(note, midi)| OpenString { note, midi })
    }
}

#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum AudioMode {
    #[default]
    Idle,
    Listening,
    Tone,
}

#[derive(Facet, Serialize, Deserialize, Clone, Debug)]
#[repr(C)]
pub enum Event {
    SelectInstrument(Instrument),
    Listen,
    Stop,
    PlayTone(u8),
    Audio { sample_rate: u32, samples: Vec<f32> },
}

#[effect(facet_typegen)]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
}

#[derive(Default)]
pub struct Model {
    instrument: Instrument,
    mode: AudioMode,
    tone: Option<u8>,
    analyser: Analyser,
    readings: [Option<Pitch>; 4],
}

impl Model {
    fn clear_audio(&mut self) {
        self.analyser.reset();
        self.readings = [None; 4];
    }
}

#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub enum Pitch {
    Live {
        cents: f32,
        position: f32,
        in_tune: bool,
    },
    Ghost {
        cents: f32,
        position: f32,
        opacity: f32,
    },
}

#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StringView {
    pub note: String,
    pub hz: f32,
    pub pitch: Option<Pitch>,
    pub playing: bool,
}

#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ViewModel {
    pub instrument: Instrument,
    pub mode: AudioMode,
    pub reference_hz: f32,
    pub strings: Vec<StringView>,
}

#[derive(Default)]
pub struct Tuner;

impl App for Tuner {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::SelectInstrument(instrument) => {
                if model.instrument != instrument {
                    model.instrument = instrument;
                    model.clear_audio();
                    if model.mode == AudioMode::Tone {
                        model.mode = AudioMode::Idle;
                        model.tone = None;
                    }
                }
            }
            Event::Listen => {
                model.clear_audio();
                model.mode = AudioMode::Listening;
                model.tone = None;
            }
            Event::Stop => {
                model.clear_audio();
                model.mode = AudioMode::Idle;
                model.tone = None;
            }
            Event::PlayTone(index) => {
                if index >= 4 {
                    return Command::done();
                }
                model.clear_audio();
                model.mode = AudioMode::Tone;
                model.tone = Some(index);
            }
            Event::Audio {
                sample_rate,
                samples,
            } => {
                if model.mode != AudioMode::Listening {
                    return Command::done();
                }
                let targets = model.instrument.strings().map(OpenString::hz);
                let Some(readings) = model.analyser.push(&samples, sample_rate, targets) else {
                    return Command::done();
                };
                if readings == model.readings {
                    return Command::done();
                }
                model.readings = readings;
            }
        }
        render()
    }

    fn view(&self, model: &Model) -> ViewModel {
        let strings = model.instrument.strings();
        ViewModel {
            instrument: model.instrument,
            mode: model.mode,
            reference_hz: A4_HZ,
            strings: strings
                .iter()
                .enumerate()
                .map(|(index, string)| StringView {
                    note: string.note.into(),
                    hz: string.hz(),
                    pitch: model.readings[index],
                    playing: model.tone == Some(index as u8),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crux_core::Core;

    #[test]
    fn audio_controls_never_carry_ghosts_into_a_new_session() {
        for event in [
            Event::Stop,
            Event::PlayTone(0),
            Event::SelectInstrument(Instrument::Bass),
        ] {
            let mut model = Model {
                mode: AudioMode::Listening,
                readings: [Some(Pitch::Ghost {
                    cents: 0.0,
                    position: 0.5,
                    opacity: 0.4,
                }); 4],
                ..Model::default()
            };
            Tuner.update(event, &mut model).expect_only_render();
            assert!(
                Tuner
                    .view(&model)
                    .strings
                    .iter()
                    .all(|string| string.pitch.is_none())
            );
        }
    }

    #[test]
    fn instrument_strings_and_tone_use_the_same_targets() {
        let core = Core::<Tuner>::new();
        for (instrument, notes) in [
            (Instrument::Violin, ["G3", "D4", "A4", "E5"]),
            (Instrument::Viola, ["C3", "G3", "D4", "A4"]),
            (Instrument::Cello, ["C2", "G2", "D3", "A3"]),
            (Instrument::Bass, ["E1", "A1", "D2", "G2"]),
        ] {
            core.process_event(Event::SelectInstrument(instrument));
            let view = core.view();
            assert_eq!(
                view.strings
                    .iter()
                    .map(|s| s.note.as_str())
                    .collect::<Vec<_>>(),
                notes
            );
            core.process_event(Event::PlayTone(0));
            let tone = core.view();
            assert_eq!(tone.mode, AudioMode::Tone);
            assert!(tone.strings[0].playing);
            assert_eq!(tone.strings[0].hz, view.strings[0].hz);
            assert!(
                core.process_event(Event::Audio {
                    samples: vec![0.0; 1920],
                    sample_rate: 48000
                })
                .is_empty()
            );
            core.process_event(Event::Stop);
            assert_eq!(core.view().mode, AudioMode::Idle);
        }
    }
}
