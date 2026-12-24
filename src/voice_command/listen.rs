//! The microphone's sound made ready for recognition: brought to 16 kHz, and, listening on
//! its own, cut into utterances where the loudness rises over the background's.

use std::collections::VecDeque;

use super::whisper::RATE;

/// A sound at another rate brought to 16 kHz, a block at a time.
#[derive(Default)]
pub struct Resampler {
    rate: u32,
    /// Input samples not used up yet.
    held: Vec<f32>,
    /// Where the next output sample starts in `held`.
    at: f64,
}

impl Resampler {
    /// `samples` at `rate`, at 16 kHz (each output sample the mean of the input's it covers).
    pub fn push(&mut self, samples: &[f32], rate: u32) -> Vec<f32> {
        if rate != self.rate {
            *self = Self { rate, ..Self::default() };
        }
        if rate == RATE as u32 {
            return samples.to_vec();
        }
        self.held.extend_from_slice(samples);
        let step = rate as f64 / RATE as f64;
        let mut out = Vec::new();
        while self.at + step.max(1.0) < self.held.len() as f64 {
            let from = self.at as usize;
            if step > 1.0 {
                let to = (self.at + step) as usize;
                let span = &self.held[from..to.max(from + 1)];
                out.push(span.iter().sum::<f32>() / span.len() as f32);
            } else {
                let f = (self.at - from as f64) as f32;
                out.push(self.held[from] * (1.0 - f) + self.held[from + 1] * f);
            }
            self.at += step;
        }
        let used = (self.at as usize).min(self.held.len());
        self.held.drain(..used);
        self.at -= used as f64;
        out
    }
}

/// The loudness is measured over blocks this long (30 ms).
const BLOCK: usize = RATE * 30 / 1000;
/// Kept before the voice rises: its first sound is soft.
const BEFORE: usize = RATE * 300 / 1000;
/// Blocks in a row over the threshold that start an utterance.
const START_BLOCKS: usize = 3;
/// Quiet blocks that end it (0.6 s).
const END_BLOCKS: usize = 20;
/// Loud blocks an utterance has at least (a click or a cough is no order).
const LEAST_BLOCKS: usize = 7;
/// Longer than this it is talk, or a noise, and no order.
const MOST: usize = RATE * 6;
/// The quietest the background is taken for (RMS of full scale).
const FLOOR: f32 = 0.002;
/// The least loudness of a voice, however quiet the background.
const LEAST_VOICE: f32 = 0.012;

/// Whether there is anything to hear in a recording: a block of it loud enough for a voice.
pub fn audible(samples: &[f32]) -> bool {
    samples.chunks(BLOCK).any(|b| rms(b) > LEAST_VOICE)
}

fn rms(block: &[f32]) -> f32 {
    (block.iter().map(|s| s * s).sum::<f32>() / block.len().max(1) as f32).sqrt()
}

/// Cuts utterances out of a sound that goes on.
pub struct Segmenter {
    /// Samples short of a block.
    part: Vec<f32>,
    /// The background's loudness.
    floor: f32,
    before: VecDeque<f32>,
    /// The utterance under way (empty: none).
    said: Vec<f32>,
    loud: usize,
    quiet: usize,
    /// One too long: nothing more until it is quiet.
    deaf: bool,
}

impl Default for Segmenter {
    fn default() -> Self {
        Self {
            part: Vec::new(),
            floor: FLOOR,
            before: VecDeque::new(),
            said: Vec::new(),
            loud: 0,
            quiet: 0,
            deaf: false,
        }
    }
}

impl Segmenter {
    /// Whether someone is speaking.
    fn speaking(&self) -> bool {
        !self.said.is_empty()
    }

    /// Forgets what is under way (the radio starts talking), not the background.
    pub fn reset(&mut self) {
        *self = Self { floor: self.floor, ..Self::default() };
    }

    /// More sound (16 kHz): the utterances that ended in it.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        // Taken out while its blocks are read (`block` changes the rest).
        let mut part = std::mem::take(&mut self.part);
        part.extend_from_slice(samples);
        let (blocks, rest) = part.as_chunks::<BLOCK>();
        let out = blocks.iter().filter_map(|b| self.block(b)).collect();
        self.part = rest.to_vec();
        out
    }

    fn block(&mut self, block: &[f32]) -> Option<Vec<f32>> {
        let level = rms(block);
        let voice = level > (self.floor * 3.0).max(LEAST_VOICE);
        // The background: down at once, up slowly (over seconds), and hardly at all while
        // somebody speaks (but a noise too long to be speech is background).
        if level < self.floor {
            self.floor = level.max(FLOOR);
        } else {
            let rise = if !self.deaf && (self.speaking() || voice) { 0.001 } else { 0.01 };
            self.floor += (level - self.floor) * rise;
        }
        if self.deaf {
            self.quiet = if voice { 0 } else { self.quiet + 1 };
            if self.quiet >= END_BLOCKS {
                self.reset();
            }
            return None;
        }
        if !self.speaking() {
            self.before.extend(block);
            let extra = self.before.len().saturating_sub(BEFORE + START_BLOCKS * BLOCK);
            self.before.drain(..extra);
            self.loud = if voice { self.loud + 1 } else { 0 };
            if self.loud >= START_BLOCKS {
                self.said = self.before.drain(..).collect();
                self.quiet = 0;
            }
            return None;
        }
        self.said.extend_from_slice(block);
        if voice {
            self.loud += 1;
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        if self.quiet >= END_BLOCKS {
            let mut said = std::mem::take(&mut self.said);
            let enough = self.loud >= LEAST_BLOCKS;
            // A little of the quiet after it is enough.
            said.truncate(said.len() - (END_BLOCKS - 7) * BLOCK);
            self.reset();
            return enough.then_some(said);
        }
        if self.said.len() > MOST {
            self.said.clear();
            self.deaf = true;
            self.quiet = 0;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone of this amplitude, `secs` long.
    fn tone(amplitude: f32, secs: f32) -> Vec<f32> {
        (0..(secs * RATE as f32) as usize).map(|i| amplitude * (i as f32 * 0.2).sin()).collect()
    }

    fn heard(sound: &[f32]) -> Vec<Vec<f32>> {
        let mut s = Segmenter::default();
        sound.chunks(700).flat_map(|c| s.push(c)).collect()
    }

    #[test]
    fn resamples_to_16_khz() {
        for rate in [8_000, 16_000, 44_100, 48_000] {
            let mut r = Resampler::default();
            let input = vec![0.5; rate as usize];
            let out: Vec<f32> = input.chunks(480).flat_map(|c| r.push(c, rate)).collect();
            assert!(out.len().abs_diff(RATE) <= 3, "{rate}: {}", out.len());
            assert!(out.iter().all(|&x| (x - 0.5).abs() < 1e-3), "{rate}");
        }
    }

    #[test]
    fn cuts_an_utterance_between_silences() {
        let mut sound = tone(0.001, 1.0);
        sound.extend(tone(0.3, 1.0));
        sound.extend(tone(0.001, 1.0));
        sound.extend(tone(0.3, 0.5));
        sound.extend(tone(0.001, 1.0));
        let out = heard(&sound);
        assert_eq!(out.len(), 2, "{:?}", out.iter().map(Vec::len).collect::<Vec<_>>());
        // The voice, what was before it and a little after.
        let secs = out[0].len() as f32 / RATE as f32;
        assert!((1.3..1.7).contains(&secs), "{secs}");
    }

    #[test]
    fn ignores_clicks_and_long_noise() {
        let mut click = tone(0.001, 0.5);
        click.extend(tone(0.5, 0.1));
        click.extend(tone(0.001, 1.0));
        assert!(heard(&click).is_empty());
        let mut noise = tone(0.3, 10.0);
        noise.extend(tone(0.001, 1.0));
        assert!(heard(&noise).is_empty());
        assert!(!audible(&tone(0.001, 1.0)));
        assert!(audible(&tone(0.1, 1.0)));
    }
}
