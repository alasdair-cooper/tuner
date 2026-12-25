//! Estimate each expected open-string fundamental from the same microphone window.
//! The window and pitch tracking use audio time, not the shell's delivery cadence.
use std::{collections::VecDeque, f32::consts::TAU, sync::Arc};

use rustfft::{Fft, FftPlanner, num_complex::Complex32};

use crate::app::Pitch;

const ANALYSIS_RATE: u32 = 6000;
const WINDOW_SECONDS: f32 = 0.22;
// At bass pitches an adjacent string's overtone can be only ~9 Hz from the
// fundamental. The longer window separates them without slowing the UI hop.
const BASS_WINDOW_SECONDS: f32 = 0.36;
const HOP_SECONDS: f32 = 0.04;
const FFT_LENGTH: usize = 4096;
const SEARCH_CENTS: f32 = 100.0;
const IN_TUNE_CENTS: f32 = 2.0;
const IN_TUNE_SECONDS: f32 = 0.16;
const OUT_OF_TUNE_SECONDS: f32 = 0.12;
const LOST_SECONDS: f32 = 0.16;
const GHOST_SECONDS: f32 = 0.5;
const GHOST_OPACITY: f32 = 0.55;
const TRACKER_WINDOW: usize = 5;
const SILENCE_RMS: f32 = 0.0006;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Reading {
    cents: f32,
    in_tune: bool,
}

impl Reading {
    fn position(self) -> f32 {
        if self.in_tune {
            return 0.5;
        }
        // Keep the shaded band at 45–55% (±2¢), but spread ±40¢ across
        // the full plot so sub-cent variation doesn't travel as far.
        let distance = self.cents.abs();
        let offset = if distance <= IN_TUNE_CENTS {
            distance / IN_TUNE_CENTS * 0.05
        } else {
            0.05 + (distance - IN_TUNE_CENTS) / (40.0 - IN_TUNE_CENTS) * 0.45
        };
        (0.5 - self.cents.signum() * offset).clamp(0.02, 0.98)
    }
}

#[derive(Default)]
pub(crate) struct Analyser {
    input: Option<Input>,
    lanes: [Lane; 4],
}

impl Analyser {
    pub(crate) fn reset(&mut self) {
        if let Some(input) = &mut self.input {
            input.reset();
        }
        self.lanes = Default::default();
    }

    pub(crate) fn push(
        &mut self,
        samples: &[f32],
        sample_rate: u32,
        targets: [f32; 4],
    ) -> Option<[Option<Pitch>; 4]> {
        if !(8000..=192000).contains(&sample_rate) {
            self.reset();
            return Some([None; 4]);
        }
        let bass = targets[0] < 50.0;
        let mut readings = None;
        if self
            .input
            .as_ref()
            .map(|input| (input.sample_rate, input.bass))
            != Some((sample_rate, bass))
        {
            self.input = Some(Input::new(sample_rate, bass));
            self.lanes = Default::default();
            readings = Some([None; 4]);
        }
        let input = self.input.as_mut().unwrap();
        for &sample in samples {
            if input.push(sample) {
                let pitches = input.detect(targets);
                let dt = input.hop as f32 / input.rate;
                readings = Some(std::array::from_fn(|i| self.lanes[i].step(pitches[i], dt)));
            }
        }
        readings
    }
}

struct Input {
    sample_rate: u32,
    bass: bool,
    stride: u32,
    rate: f32,
    decimation_count: u32,
    decimation_sum: f32,
    window: Vec<f32>,
    window_gain: f32,
    hop: usize,
    until_analysis: usize,
    samples: VecDeque<f32>,
    fft: Arc<dyn Fft<f32>>,
    spectrum: Vec<Complex32>,
    scratch: Vec<Complex32>,
}

impl Input {
    fn new(sample_rate: u32, bass: bool) -> Self {
        // Box-filter each group before decimating. All fundamentals we need are
        // below 700 Hz, comfortably away from the decimated Nyquist limit.
        let stride = sample_rate / ANALYSIS_RATE;
        let rate = sample_rate as f32 / stride as f32;
        let seconds = if bass {
            BASS_WINDOW_SECONDS
        } else {
            WINDOW_SECONDS
        };
        let len = (rate * seconds).round() as usize;
        let window: Vec<f32> = (0..len)
            .map(|i| 0.5 - 0.5 * (TAU * i as f32 / (len - 1) as f32).cos())
            .collect();
        let fft = FftPlanner::new().plan_fft_forward(FFT_LENGTH);
        Self {
            sample_rate,
            bass,
            stride,
            rate,
            decimation_count: 0,
            decimation_sum: 0.0,
            window_gain: window.iter().sum::<f32>() / 2.0,
            window,
            hop: (rate * HOP_SECONDS).round() as usize,
            until_analysis: len,
            samples: VecDeque::with_capacity(len),
            spectrum: vec![Complex32::default(); FFT_LENGTH],
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
        }
    }

    fn reset(&mut self) {
        self.samples.clear();
        self.until_analysis = self.window.len();
        self.decimation_sum = 0.0;
        self.decimation_count = 0;
    }

    fn push(&mut self, sample: f32) -> bool {
        if sample.is_finite() {
            self.decimation_sum += sample.clamp(-1.0, 1.0);
        }
        self.decimation_count += 1;
        if self.decimation_count < self.stride {
            return false;
        }
        if self.samples.len() == self.window.len() {
            self.samples.pop_front();
        }
        self.samples
            .push_back(self.decimation_sum / self.stride as f32);
        self.decimation_sum = 0.0;
        self.decimation_count = 0;
        self.until_analysis -= 1;
        if self.until_analysis != 0 {
            return false;
        }
        self.until_analysis = self.hop;
        true
    }

    fn detect(&mut self, targets: [f32; 4]) -> [Option<f32>; 4] {
        // Don't keep showing an old pitch because the analysis window still
        // includes a note that just stopped.
        let recent_power: f32 = self
            .samples
            .iter()
            .rev()
            .take(self.hop)
            .map(|s| s * s)
            .sum();
        if recent_power < self.hop as f32 * SILENCE_RMS * SILENCE_RMS {
            return [None; 4];
        }
        let mean = self.samples.iter().sum::<f32>() / self.samples.len() as f32;
        let mut power = 0.0;
        self.spectrum.fill(Complex32::default());
        for ((value, sample), weight) in self
            .spectrum
            .iter_mut()
            .zip(&self.samples)
            .zip(&self.window)
        {
            let centred = sample - mean;
            power += centred * centred;
            value.re = centred * weight;
        }
        let rms = (power / self.samples.len() as f32).sqrt();
        if rms < SILENCE_RMS {
            return [None; 4];
        }

        self.fft
            .process_with_scratch(&mut self.spectrum, &mut self.scratch);
        // A candidate must rise above the noise floor and have meaningful
        // energy relative to the rest of the input. Don't infer a string from
        // a higher harmonic alone; harmonics of other strings can coincide.
        let min_peak = (self.window_gain * (rms * 0.12).max(0.0005)).powi(2);
        targets.map(|hz| self.find_fundamental(hz, min_peak))
    }

    fn find_fundamental(&self, target_hz: f32, min_peak: f32) -> Option<f32> {
        let bin_hz = self.rate / FFT_LENGTH as f32;
        let bin = target_hz / bin_hz;
        let width = 2_f32.powf(SEARCH_CENTS / 1200.0);
        let first = (bin / width).floor() as usize;
        let last = (bin * width).ceil() as usize;
        let power = |index: usize| self.spectrum[index].norm_sqr();
        let mut strongest = min_peak;
        let mut pitch = None;
        for index in first..=last {
            let (left, center, right) = (power(index - 1), power(index), power(index + 1));
            if center <= strongest || center <= left || center < right {
                continue;
            }
            // Interpolate the peak in log magnitude for sub-bin precision.
            let (a, b, c) = (
                left.max(f32::MIN_POSITIVE).ln(),
                center.ln(),
                right.max(f32::MIN_POSITIVE).ln(),
            );
            let offset = 0.5 * (a - c) / (a - 2.0 * b + c);
            let hz = (index as f32 + offset) * bin_hz;
            let cents = 1200.0 * (hz / target_hz).log2();
            if cents.abs() <= SEARCH_CENTS {
                strongest = center;
                pitch = Some(cents);
            }
        }
        pitch
    }
}

#[derive(Default)]
struct Lane {
    tracker: Tracker,
    pitch: Option<Pitch>,
}

impl Lane {
    fn step(&mut self, cents: Option<f32>, dt: f32) -> Option<Pitch> {
        self.pitch = match (self.tracker.step(cents, dt), self.pitch) {
            (Some(reading), _) => Some(Pitch::Live {
                cents: reading.cents,
                position: reading.position(),
                in_tune: reading.in_tune,
            }),
            // Only an absent pitch leaves an afterimage. If the estimates
            // became too erratic to trust, drop the marker instead.
            (
                None,
                Some(Pitch::Live {
                    cents: last,
                    position,
                    ..
                }),
            ) if cents.is_none() => Some(Pitch::Ghost {
                cents: last,
                position,
                opacity: GHOST_OPACITY,
            }),
            (
                None,
                Some(Pitch::Ghost {
                    cents,
                    position,
                    opacity,
                }),
            ) => {
                let opacity = opacity - GHOST_OPACITY * dt / GHOST_SECONDS;
                (opacity > 0.0).then_some(Pitch::Ghost {
                    cents,
                    position,
                    opacity,
                })
            }
            _ => None,
        };
        self.pitch
    }
}

#[derive(Default)]
struct Tracker {
    recent: VecDeque<f32>,
    estimate: Option<f32>,
    in_tune: bool,
    band_change_for: f32,
    lost_for: f32,
}

impl Tracker {
    fn step(&mut self, cents: Option<f32>, dt: f32) -> Option<Reading> {
        let Some(cents) = cents else {
            return self.missing(dt);
        };
        if self.recent.len() == TRACKER_WINDOW {
            self.recent.pop_front();
        }
        self.recent.push_back(cents);
        if self.recent.len() < TRACKER_WINDOW {
            return None;
        }
        let mut recent = std::array::from_fn::<_, TRACKER_WINDOW, _>(|i| self.recent[i]);
        recent.sort_by(f32::total_cmp);
        let median = recent[2];
        let spread = recent[4] - recent[0];
        let middle_spread = recent[3] - recent[1];
        if middle_spread > 16.0 {
            return self.missing(dt);
        }
        self.lost_for = 0.0;

        let estimate = if let Some(previous) = self.estimate {
            // The median ignores short spikes. Damp wavering more heavily than
            // a sustained adjustment whose recent samples agree.
            let time_constant = if spread <= 3.0 { 0.11 } else { 0.28 };
            let gain = 1.0 - (-dt / time_constant).exp();
            previous + (median - previous) * gain
        } else if spread <= 7.0 {
            median
        } else {
            return None;
        };
        self.estimate = Some(estimate);

        let (should_change, dwell) = if self.in_tune {
            (estimate.abs() > IN_TUNE_CENTS, OUT_OF_TUNE_SECONDS)
        } else {
            (
                estimate.abs() <= IN_TUNE_CENTS
                    && median.abs() <= IN_TUNE_CENTS
                    && middle_spread <= 2.0 * IN_TUNE_CENTS,
                IN_TUNE_SECONDS,
            )
        };
        if should_change {
            self.band_change_for += dt;
            if self.band_change_for >= dwell {
                self.in_tune = !self.in_tune;
                self.band_change_for = 0.0;
            }
        } else {
            self.band_change_for = 0.0;
        }
        self.reading()
    }

    fn missing(&mut self, dt: f32) -> Option<Reading> {
        // A brief bow reversal shouldn't make the dot disappear. Don't count
        // interrupted audio towards either in-tune or out-of-tune confirmation.
        self.band_change_for = 0.0;
        self.lost_for += dt;
        if self.lost_for >= LOST_SECONDS {
            *self = Self::default();
        }
        self.reading()
    }

    fn reading(&self) -> Option<Reading> {
        self.estimate.map(|cents| Reading {
            cents: (cents * 10.0).round() / 10.0,
            in_tune: self.in_tune,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGETS: [f32; 4] = [41.2034, 55.0, 73.4162, 97.9989];

    fn live(pitch: Option<Pitch>) -> Reading {
        let Some(Pitch::Live { cents, in_tune, .. }) = pitch else {
            panic!("expected live reading, got {pitch:?}");
        };
        Reading { cents, in_tune }
    }

    fn feed(analyser: &mut Analyser, rate: u32, notes: [Option<f32>; 4]) -> [Option<Pitch>; 4] {
        let mut last = None;
        for block in 0..20 {
            let samples: Vec<_> = (0..rate / 25)
                .map(|sample| {
                    let t = (block * (rate / 25) + sample) as f32 / rate as f32;
                    TARGETS
                        .iter()
                        .zip(notes)
                        .filter_map(|(&hz, cents)| {
                            cents.map(|cents| hz * 2_f32.powf(cents / 1200.0))
                        })
                        .map(|hz| {
                            let phase = TAU * hz * t;
                            0.09 * phase.sin()
                                + 0.11 * (2.0 * phase).sin()
                                + 0.06 * (3.0 * phase).sin()
                        })
                        .sum()
                })
                .collect();
            last = analyser.push(&samples, rate, TARGETS).or(last);
        }
        last.unwrap()
    }

    #[test]
    fn separates_four_bass_strings_at_browser_and_android_rates() {
        let cents = [-12.0, 0.5, 6.0, -23.0];
        for rate in [44100, 48000] {
            let readings = feed(&mut Analyser::default(), rate, cents.map(Some));
            for (i, (reading, expected)) in readings.iter().zip(cents).enumerate() {
                let Reading { cents, in_tune } = live(*reading);
                assert!(
                    (cents - expected).abs() < 1.0,
                    "{rate} Hz, string {i}: {cents} vs {expected}"
                );
                assert_eq!(in_tune, i == 1);
            }
        }
    }

    #[test]
    fn does_not_mark_missing_strings_and_clears_previous_dots() {
        let mut analyser = Analyser::default();
        let readings = feed(&mut analyser, 48000, [Some(-12.0), None, Some(5.0), None]);
        assert!(readings[0].is_some() && readings[2].is_some());
        assert_eq!([readings[1], readings[3]], [None; 2]);
        assert_eq!(feed(&mut analyser, 48000, [None; 4]), [None; 4]);
    }

    #[test]
    fn ghost_stays_at_the_last_position_then_fades_out() {
        let mut lane = Lane::default();
        for _ in 0..12 {
            lane.step(Some(-12.0), HOP_SECONDS);
        }
        let Some(Pitch::Live { position: last, .. }) = lane.pitch else {
            panic!("pitch did not settle");
        };
        for _ in 0..3 {
            assert!(matches!(
                lane.step(None, HOP_SECONDS),
                Some(Pitch::Live { .. })
            ));
        }
        assert_eq!(
            lane.step(None, HOP_SECONDS),
            Some(Pitch::Ghost {
                cents: -12.0,
                position: last,
                opacity: GHOST_OPACITY
            })
        );
        let mut previous = GHOST_OPACITY;
        for _ in 0..(GHOST_SECONDS / HOP_SECONDS).floor() as usize {
            let Some(Pitch::Ghost {
                position, opacity, ..
            }) = lane.step(None, HOP_SECONDS)
            else {
                panic!("ghost faded early");
            };
            assert_eq!(position, last);
            assert!(opacity > 0.0 && opacity < previous);
            previous = opacity;
        }
        assert_eq!(lane.step(None, HOP_SECONDS), None);
        assert_eq!(lane.step(None, HOP_SECONDS), None);
    }

    #[test]
    fn newly_settled_pitch_replaces_ghost_without_waiting_for_it_to_fade() {
        let mut lane = Lane::default();
        for _ in 0..12 {
            lane.step(Some(0.0), HOP_SECONDS);
        }
        assert!(live(lane.pitch).in_tune);
        for _ in 0..4 {
            lane.step(None, HOP_SECONDS);
        }
        assert!(matches!(
            lane.pitch,
            Some(Pitch::Ghost { position: 0.5, .. })
        ));
        for _ in 0..(TRACKER_WINDOW - 1) {
            assert!(matches!(
                lane.step(Some(12.0), HOP_SECONDS),
                Some(Pitch::Ghost { .. })
            ));
        }
        assert_eq!(live(lane.step(Some(12.0), HOP_SECONDS)).cents, 12.0);
    }

    #[test]
    fn brief_pitch_excursion_in_pcm_does_not_follow_through_to_the_dots() {
        let rate = 48000;
        let targets = [130.8128, 196.0, 293.6648, 440.0];
        let mut analyser = Analyser::default();
        let mut phases = [0.0; 2];
        let mut readings = [None; 4];
        for frame in 0..40 {
            let samples: Vec<_> = (0..rate / 25)
                .map(|i| {
                    let cents = match (frame, i) {
                        (12, 0..480) => 20.0,
                        (22.., _) => 0.0,
                        _ => -12.0,
                    };
                    let pitches = [targets[0] * 2_f32.powf(cents / 1200.0), targets[1]];
                    phases
                        .iter_mut()
                        .zip(pitches)
                        .map(|(phase, hz)| {
                            *phase = (*phase + TAU * hz / rate as f32) % TAU;
                            0.09 * phase.sin() + 0.06 * (*phase * 2.0).sin()
                        })
                        .sum()
                })
                .collect();
            readings = analyser.push(&samples, rate, targets).unwrap_or(readings);
            if (12..22).contains(&frame) {
                assert!((live(readings[0]).cents + 12.0).abs() < 4.0);
                assert!(live(readings[1]).in_tune);
            }
            if frame == 34 {
                assert!(live(readings[0]).cents.abs() <= IN_TUNE_CENTS);
            }
        }
        assert!(live(readings[0]).in_tune);
        assert!(live(readings[1]).in_tune);
        assert_eq!(readings[2..], [None; 2]);
    }

    #[test]
    fn one_bow_transient_does_not_move_a_dot_but_a_sustained_adjustment_does() {
        let mut tracker = Tracker::default();
        let mut output = None;
        for _ in 0..TRACKER_WINDOW {
            output = tracker.step(Some(-12.0), 0.04);
        }
        assert_eq!(output.unwrap().cents, -12.0);
        for _ in 0..2 {
            assert_eq!(tracker.step(Some(25.0), 0.04).unwrap().cents, -12.0);
        }
        for _ in 0..16 {
            output = tracker.step(Some(0.0), 0.04);
        }
        let output = output.unwrap();
        assert!(output.in_tune && output.cents.abs() <= 0.3);
    }

    #[test]
    fn sustained_bow_wobble_does_not_sweep_the_meter() {
        let mut tracker = Tracker::default();
        for _ in 0..20 {
            tracker.step(Some(-10.0), HOP_SECONDS);
        }
        let (mut top, mut bottom) = (1.0_f32, 0.0_f32);
        for frame in 0..100 {
            let cents = -10.0 + 5.0 * (TAU * 2.4 * frame as f32 * HOP_SECONDS).sin();
            let position = tracker.step(Some(cents), HOP_SECONDS).unwrap().position();
            top = top.min(position);
            bottom = bottom.max(position);
        }
        assert!(
            bottom - top < 0.055,
            "dot traveled {:.1}%",
            (bottom - top) * 100.0
        );
    }

    #[test]
    fn onset_needs_consistency_and_green_needs_dwell() {
        let mut tracker = Tracker::default();
        for cents in [-28.0, 0.0, 0.5, 0.0, 0.0] {
            assert!(tracker.step(Some(cents), HOP_SECONDS).is_none());
        }
        for _ in 0..3 {
            assert!(!tracker.step(Some(0.0), HOP_SECONDS).unwrap().in_tune);
        }
        assert!(tracker.step(Some(0.0), HOP_SECONDS).unwrap().in_tune);

        // Short reversals should neither drop the in-tune dot nor make it
        // jump to a stale pitch when the signal comes back.
        for _ in 0..2 {
            assert!(tracker.step(None, HOP_SECONDS).unwrap().in_tune);
        }
        assert!(tracker.step(Some(0.5), HOP_SECONDS).unwrap().in_tune);
        for _ in 0..3 {
            assert!(tracker.step(None, HOP_SECONDS).is_some());
        }
        assert!(tracker.step(None, HOP_SECONDS).is_none());
    }

    #[test]
    fn in_tune_stays_centered_through_a_wobble_but_not_a_real_change() {
        let mut tracker = Tracker::default();
        for _ in 0..18 {
            tracker.step(Some(0.0), HOP_SECONDS);
        }
        for frame in 0..100 {
            let cents = 4.0 * (TAU * 2.4 * frame as f32 * HOP_SECONDS).sin();
            let reading = tracker.step(Some(cents), HOP_SECONDS).unwrap();
            assert!(reading.in_tune);
            assert_eq!(reading.position(), 0.5);
        }
        let mut output = None;
        for _ in 0..14 {
            output = tracker.step(Some(8.0), HOP_SECONDS);
        }
        let output = output.unwrap();
        assert!(!output.in_tune && output.position() < 0.45);
    }
}
