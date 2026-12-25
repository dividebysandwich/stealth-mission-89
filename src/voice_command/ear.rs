//! In flight: the microphone while the voice order key is held (or whenever somebody speaks),
//! each utterance recognized on a thread of its own, and the order it was handed to the radio
//! menu.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::mpsc;

use bevy::prelude::*;
use stealth_i18n::t_in;

use super::listen::{self, Resampler, Segmenter};
use super::model;
use super::orders::{self, Phrases};
use super::whisper::{Heard, RATE, Whisper};
use crate::combat::Combat;
use crate::input::{FlightControls, InputBlock};
use crate::player_notices::PlayerNotices;
use crate::radio_menu::RadioMenu;
use crate::settings::{AppState, Settings, VoiceOrders};
use crate::voice::{Mic, Voice};

/// Recorded before the key, for who speaks as he presses it.
const BEFORE: usize = RATE / 5;
/// Recorded after the key is let go: the last word, and the microphone's delay.
const TAIL_S: f32 = 0.25;
/// An order under the key is at most this long.
const MOST: usize = RATE * 8;
/// Nothing is listened to on its own until this long after the radio stops.
const HUSH_S: f32 = 0.4;
/// Told when the recognition's thread is gone.
const STOPPED: &str = "speech recognition stopped";

pub struct VoiceCommandPlugin;

impl Plugin for VoiceCommandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ear>()
            .add_systems(OnEnter(AppState::Flight), prepare)
            .add_systems(
                Update,
                (listen, answer)
                    .chain()
                    // A test script holds the key there.
                    .after(crate::script::ScriptSet)
                    .run_if(in_state(AppState::Flight))
                    .run_if(resource_exists::<Combat>),
            )
            .add_systems(OnExit(AppState::Flight), forget);
    }
}

#[derive(Resource, Default)]
struct Ear {
    /// The model is there (looked up on entering the flight).
    ready: bool,
    mic: Option<Mic>,
    /// `--voice-file`: a recording instead of the microphone, and where it has got to.
    file: Option<(Vec<f32>, u32, usize)>,
    resampler: Resampler,
    segmenter: Segmenter,
    /// The sound just before now.
    before: VecDeque<f32>,
    /// What is said under the key, and the seconds since it was let go.
    held: Option<(Vec<f32>, f32)>,
    /// The key was held last frame.
    key: bool,
    /// The microphone's failure has been told.
    told: bool,
    /// Seconds left before listening on its own again.
    hush: f32,
    worker: Option<Worker>,
}

impl Ear {
    /// The microphone's (or the recording's) sound since the last frame, at 16 kHz.
    fn hear(&mut self, dt: f32, gain: f32) -> Vec<f32> {
        let (mut samples, rate) = match (&mut self.file, &self.mic) {
            (Some((sound, rate, at)), _) => {
                let n = ((*rate as f32 * dt) as usize).min(sound.len());
                let out = (0..n).map(|k| sound[(*at + k) % sound.len()]).collect();
                *at = (*at + n) % sound.len().max(1);
                (out, Some(*rate))
            }
            (None, Some(mic)) => mic.take(),
            (None, None) => (Vec::new(), None),
        };
        for s in &mut samples {
            *s = (*s * gain).clamp(-1.0, 1.0);
        }
        match rate {
            Some(rate) => self.resampler.push(&samples, rate),
            None => Vec::new(),
        }
    }

    /// Hands an utterance to the recognition (not while two are waiting already); false if
    /// its thread is gone.
    fn recognize(
        &mut self,
        samples: Vec<f32>,
        by_key: bool,
        settings: &Settings,
        menu: &RadioMenu,
    ) -> bool {
        let lang = orders::spoken_language(stealth_i18n::language(), settings.voice_orders_english);
        let worker = self.worker.get_or_insert_with(Worker::start);
        if worker.waiting >= 2 {
            return true;
        }
        let job = Job {
            samples,
            lang: orders::whisper_code(lang),
            phrases: Phrases::new(lang, menu.crew),
            by_key,
        };
        if worker.jobs.send(job).is_err() {
            self.worker = None;
            return false;
        }
        worker.waiting += 1;
        true
    }
}

/// An utterance to recognize.
struct Job {
    samples: Vec<f32>,
    lang: &'static str,
    phrases: Phrases,
    by_key: bool,
}

struct Answer {
    phrases: Phrases,
    by_key: bool,
    heard: Result<Heard, String>,
}

/// The recognition's thread (the model loaded with its first utterance; dropped with it).
struct Worker {
    jobs: mpsc::Sender<Job>,
    answers: Mutex<mpsc::Receiver<Answer>>,
    waiting: usize,
}

impl Worker {
    fn start() -> Self {
        let (jobs, rx) = mpsc::channel::<Job>();
        let (tx, answers) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("speech".into()).spawn(move || {
            let mut model = None;
            for job in rx {
                let model = model.get_or_insert_with(|| {
                    Whisper::load(&model::dir().ok_or("no home directory")?)
                });
                let heard = match model {
                    Ok(w) => {
                        w.recognize(&job.samples, job.lang, &job.phrases.text, orders::is_speech)
                    }
                    Err(e) => Err(e.clone()),
                };
                let answer = Answer { phrases: job.phrases, by_key: job.by_key, heard };
                if tx.send(answer).is_err() {
                    break;
                }
            }
        });
        if let Err(e) = spawned {
            warn!("speech thread: {e}");
        }
        Self { jobs, answers: Mutex::new(answers), waiting: 0 }
    }
}

fn prepare(mut ear: ResMut<Ear>) {
    ear.ready = model::installed();
    ear.file = crate::voice::test_recording().map(|(sound, rate)| (sound, rate, 0));
}

/// Takes the sound: under the key, or cut into utterances when listening on its own.
#[allow(clippy::too_many_arguments)]
fn listen(
    settings: Res<Settings>,
    controls: Res<FlightControls>,
    block: Res<InputBlock>,
    time: Res<Time<Real>>,
    voice: Res<Voice>,
    tts: Res<crate::tts::Tts>,
    menu: Res<RadioMenu>,
    mut ear: ResMut<Ear>,
    mut notices: ResMut<PlayerNotices>,
) {
    let lang = settings.radio_language();
    let key = controls.voice_command && !block.0;
    let was = std::mem::replace(&mut ear.key, key);
    let pressed = key && !was;
    let mode = settings.voice_orders;
    if mode == VoiceOrders::Off {
        ear.mic = None;
        ear.held = None;
        return;
    }
    // (A download may end after the flight has begun: looked up again at a press.)
    ear.ready |= pressed && model::installed();
    if !ear.ready {
        if pressed {
            notices.voice_said(t_in!(lang, "vo-no-model").to_string());
        }
        return;
    }
    // Listening on its own, the microphone opens with the flight; else at the first press of
    // the key (as the coop radio's).
    if ear.file.is_none() && ear.mic.is_none() && (key || mode == VoiceOrders::Auto) {
        ear.mic = Some(Mic::open(&settings.mic_device));
    }
    if let Some(e) = ear.mic.as_ref().and_then(Mic::error) {
        if key || !ear.told {
            ear.told = true;
            notices.voice_said(t_in!(lang, "vo-error", error = e.as_str()));
        }
        ear.held = None;
        return;
    }
    let dt = time.delta_secs();
    // A recording starts over with the key.
    if pressed
        && ear.held.is_none()
        && let Some((_, _, at)) = &mut ear.file
    {
        *at = 0;
        ear.before.clear();
    }
    let sound = ear.hear(dt, settings.mic_gain);
    // The radio's loudspeaker, or this player talking to the others, is no order to him.
    let radio = controls.talk || tts.busy() || !voice.mix().talking().is_empty();
    ear.hush = if radio { HUSH_S } else { (ear.hush - dt).max(0.0) };
    if key {
        let before = std::mem::take(&mut ear.before);
        let (said, released) = ear.held.get_or_insert_with(|| (before.into(), 0.0));
        *released = 0.0;
        if said.len() < MOST {
            said.extend(&sound);
        }
        ear.segmenter.reset();
        notices.voice_said(t_in!(lang, "vo-listening").to_string());
        return;
    }
    ear.before.extend(&sound);
    let extra = ear.before.len().saturating_sub(BEFORE);
    ear.before.drain(..extra);
    if let Some((mut said, released)) = ear.held.take() {
        said.extend(&sound);
        let released = released + dt;
        if released < TAIL_S {
            ear.held = Some((said, released));
        } else if listen::audible(&said) && said.len() > RATE * 3 / 10 {
            if !ear.recognize(said, true, &settings, &menu) {
                notices.voice_said(t_in!(lang, "vo-error", error = STOPPED));
            }
        } else {
            notices.voice_said(t_in!(lang, "vo-nothing-heard").to_string());
        }
    } else if mode == VoiceOrders::Auto {
        if ear.hush > 0.0 || block.0 {
            ear.segmenter.reset();
        } else {
            for said in ear.segmenter.push(&sound) {
                if !ear.recognize(said, false, &settings, &menu) {
                    notices.voice_said(t_in!(lang, "vo-error", error = STOPPED));
                }
            }
        }
    }
}

/// What the recognition made of an utterance: the radio menu's order, or why not.
fn answer(
    mut ear: ResMut<Ear>,
    block: Res<InputBlock>,
    settings: Res<Settings>,
    mut menu: ResMut<RadioMenu>,
    mut notices: ResMut<PlayerNotices>,
) {
    let lang = settings.radio_language();
    // One at a time: the menu takes one a frame.
    if menu.voice_pick.is_some() {
        return;
    }
    let Some(worker) = &mut ear.worker else { return };
    let received = worker.answers.get_mut().ok().map(|a| a.try_recv());
    let answer = match received {
        Some(Ok(a)) => a,
        Some(Err(mpsc::TryRecvError::Empty)) => return,
        // The thread died.
        _ => {
            ear.worker = None;
            notices.voice_said(t_in!(lang, "vo-error", error = STOPPED));
            return;
        }
    };
    worker.waiting = worker.waiting.saturating_sub(1);
    if block.0 {
        return;
    }
    let heard = match answer.heard {
        Ok(h) => h,
        Err(e) => {
            warn!("speech recognition: {e}");
            notices.voice_said(t_in!(lang, "vo-error", error = e.as_str()));
            return;
        }
    };
    let phrase = heard.phrase.and_then(|k| Some((k, answer.phrases.text.get(k)?)));
    let order = phrase.filter(|(_, p)| orders::accept(&heard.text, p, heard.gap, heard.no_speech));
    // What was said besides orders stays out of the log.
    debug!("speech: {:?}, phrase {phrase:?}, gap {:.1}", heard.text, heard.gap);
    if let Some((k, p)) = order {
        info!("voice order: {p}");
        let mut orders = answer.phrases.orders.get(k).cloned().unwrap_or_default();
        orders.retain(|o| answer.by_key || !o.key_only());
        menu.voice_pick = (!orders.is_empty()).then_some(orders);
        notices.voice = None;
    } else if answer.by_key {
        // The words are shown where the panel's font has their letters.
        let words = heard.text.trim_end_matches(['.', ' ']);
        notices.voice_said(if !orders::is_speech(words) {
            t_in!(lang, "vo-nothing-heard").to_string()
        } else if crate::font::stroke_draws(words) {
            t_in!(lang, "vo-heard", words = words)
        } else {
            t_in!(lang, "vo-not-an-order").to_string()
        });
    }
}

/// The flight is over: the microphone closes and the model is let go of.
fn forget(mut ear: ResMut<Ear>, mut notices: ResMut<PlayerNotices>) {
    *ear = Ear::default();
    notices.voice = None;
}
