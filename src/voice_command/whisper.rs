//! OpenAI's Whisper run through `rten`: a few seconds of 16 kHz speech in, its words out, and
//! which of the given phrases they are the closest to.
//!
//! The ONNX export of Hugging Face's `onnx-community/whisper-*`: an encoder over 30 s of log-mel
//! spectrogram, and a decoder that writes one token at a time, keeping its attention keys and
//! values between steps. The phrase is found by the model's own odds: a best-first search over
//! the tree of the phrases' tokens gives the most probable one, so a command is picked even when
//! the words written freely are a little off. (The quantized encoder runs wrong in `rten`: the
//! encoder is the full precision one, the decoder the quantized one.)

use std::collections::{BTreeMap, HashMap};
use std::f32::consts::{PI, TAU};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use rten::{Model, NodeId, RunOptions, ThreadPool, Value, ValueOrView};
use rten_tensor::NdTensor;
use rten_tensor::prelude::*;

/// Samples a second the model hears.
pub const RATE: usize = 16_000;

const N_FFT: usize = 400;
const HOP: usize = 160;
const MELS: usize = 80;
/// Spectrogram frames the encoder takes: 30 s.
const FRAMES: usize = 3000;

/// Words written at most for one utterance (a command is a few).
const MAX_TOKENS: usize = 32;

/// Threads recognition runs on: a few, so it doesn't take the CPU from the frame.
const THREADS: usize = 2;

/// Phrases this much less probable than the words written freely are not looked at.
const SEARCH_MARGIN: f32 = 30.0;
/// Steps of the search at most (a command takes a few).
const SEARCH_STEPS: usize = 120;

fn options() -> RunOptions {
    static POOL: OnceLock<Arc<ThreadPool>> = OnceLock::new();
    let pool = POOL.get_or_init(|| Arc::new(ThreadPool::with_num_threads(THREADS)));
    RunOptions::default().with_thread_pool(Some(pool.clone()))
}

/// What was heard.
#[derive(Debug)]
pub struct Heard {
    /// The words written freely.
    pub text: String,
    /// The model's own estimate that there is no speech at all (0..1).
    pub no_speech: f32,
    /// The most probable of the phrases (its index), if any came near.
    pub phrase: Option<usize>,
    /// How much less probable that phrase is than the free words (sum of log probabilities: 0
    /// when they are the same words, large when something else was said).
    pub gap: f32,
}

pub struct Whisper {
    encoder: Model,
    decoder: Model,
    /// Token id to the token's bytes.
    words: Vec<Vec<u8>>,
    /// Token to its id, to write the phrases in tokens.
    ids: HashMap<String, u32>,
    /// Byte pair encoding's merges, their rank the order.
    merges: HashMap<(String, String), usize>,
    /// The character each byte is written as in a token.
    chars: Vec<char>,
    /// The special tokens by name (`<|fr|>`).
    special: HashMap<String, u32>,
    filters: Vec<f32>,
    window: Vec<f32>,
    /// cos and sin of the Fourier transform, a turn in `N_FFT` steps.
    turn: Vec<(f32, f32)>,
}

/// The byte each character of a BPE token stands for (GPT-2's `bytes_to_unicode`, reversed).
fn byte_table() -> HashMap<char, u8> {
    let printable = |b: u32| matches!(b, 33..=126 | 161..=172 | 174..=255);
    let mut table = HashMap::new();
    let mut spare = 256;
    for b in 0..256u32 {
        let c = if printable(b) {
            b
        } else {
            spare += 1;
            spare - 1
        };
        table.insert(char::from_u32(c).expect("below the surrogates"), b as u8);
    }
    table
}

/// The mel filters (Slaney's scale and area normalisation, as librosa's and Whisper's):
/// `MELS` rows of `N_FFT / 2 + 1` weights.
fn mel_filters() -> Vec<f32> {
    const BREAK_HZ: f32 = 1000.0;
    const BREAK_MEL: f32 = 15.0;
    let step = 6.4f32.ln() / 27.0;
    let to_mel = |hz: f32| {
        if hz < BREAK_HZ { hz * 3.0 / 200.0 } else { BREAK_MEL + (hz / BREAK_HZ).ln() / step }
    };
    let to_hz = |mel: f32| {
        if mel < BREAK_MEL {
            mel * 200.0 / 3.0
        } else {
            BREAK_HZ * ((mel - BREAK_MEL) * step).exp()
        }
    };
    let top = to_mel(RATE as f32 / 2.0);
    let points: Vec<f32> =
        (0..MELS + 2).map(|i| to_hz(top * i as f32 / (MELS + 1) as f32)).collect();
    let bins = N_FFT / 2 + 1;
    let mut filters = vec![0.0; MELS * bins];
    for m in 0..MELS {
        let (low, mid, high) = (points[m], points[m + 1], points[m + 2]);
        for k in 0..bins {
            let hz = k as f32 * RATE as f32 / N_FFT as f32;
            let w = ((hz - low) / (mid - low)).min((high - hz) / (high - mid)).max(0.0);
            filters[m * bins + k] = w * 2.0 / (high - low);
        }
    }
    filters
}

/// Log of the sum of the exponentials: what turns logits into log probabilities.
fn log_sum(row: &[f32]) -> f32 {
    let max = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    max + row.iter().map(|x| (x - max).exp()).sum::<f32>().ln()
}

/// The tree of the phrases' tokens.
#[derive(Default)]
struct Tree {
    /// Each node's children by token.
    children: Vec<BTreeMap<u32, usize>>,
    /// The phrase ending at a node.
    leaf: Vec<Option<usize>>,
}

impl Tree {
    fn add(&mut self, tokens: &[u32], phrase: usize) {
        let mut at = 0;
        for &t in tokens {
            at = match self.children[at].get(&t) {
                Some(&n) => n,
                None => {
                    let n = self.children.len();
                    self.children.push(BTreeMap::new());
                    self.leaf.push(None);
                    self.children[at].insert(t, n);
                    n
                }
            };
        }
        self.leaf[at].get_or_insert(phrase);
    }
}

/// A node of the tree yet to look at: the log probability down to it, and what the decoder had
/// written before its token.
struct Open {
    score: f32,
    node: usize,
    token: u32,
    written: Arc<Vec<Value>>,
}

/// What one step of the decoder gives: the logits, what is written, the audio's cache.
type Step = (NdTensor<f32, 3>, Vec<Value>, Vec<Value>);

/// The decoder's inputs and outputs. Its cache is, per layer, the keys and values of what it
/// has written (they grow with each token) and those of the audio (made at the first step,
/// then the same: kept once, they are large).
struct Decoder {
    ids: NodeId,
    audio: NodeId,
    cached: NodeId,
    logits: NodeId,
    past_written: Vec<NodeId>,
    present_written: Vec<NodeId>,
    past_audio: Vec<NodeId>,
    present_audio: Vec<NodeId>,
}

impl Whisper {
    /// The model in `dir`. Maps the two networks rather than reading them: the files must not
    /// change while it is loaded.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let model = |name: &str| {
            let path = dir.join(name);
            // SAFETY: the files were checked as downloaded and are only deleted once unloaded.
            unsafe { Model::load_mmap(&path) }.map_err(|e| format!("{}: {e}", path.display()))
        };
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let json = |name: &str| -> Result<HashMap<String, u32>, String> {
            serde_json::from_str(&read(name)?).map_err(|e| format!("{name}: {e}"))
        };
        let table = byte_table();
        let ids = json("vocab.json")?;
        let mut words = vec![Vec::new(); ids.len()];
        for (token, &id) in &ids {
            if let Some(w) = words.get_mut(id as usize) {
                *w = token.chars().filter_map(|c| table.get(&c).copied()).collect();
            }
        }
        let merges = read("merges.txt")?
            .lines()
            .filter(|l| !l.starts_with("#version"))
            .filter_map(|l| l.split_once(' ').map(|(a, b)| (a.to_string(), b.to_string())))
            .enumerate()
            .map(|(rank, pair)| (pair, rank))
            .collect();
        let mut chars = vec![' '; 256];
        for (&c, &b) in &table {
            chars[b as usize] = c;
        }
        Ok(Self {
            encoder: model("encoder_model.onnx")?,
            decoder: model("decoder_model_merged_int8.onnx")?,
            words,
            ids,
            merges,
            chars,
            special: json("added_tokens.json")?,
            filters: mel_filters(),
            window: (0..N_FFT).map(|i| (PI * i as f32 / N_FFT as f32).sin().powi(2)).collect(),
            turn: (0..N_FFT)
                .map(|i| {
                    let a = TAU * i as f32 / N_FFT as f32;
                    (a.cos(), a.sin())
                })
                .collect(),
        })
    }

    /// The tokens of `text` (byte pair encoding by the model's merges, each word with the space
    /// before it).
    fn encode(&self, text: &str) -> Vec<u32> {
        let mut words: Vec<String> = Vec::new();
        let mut letters = None;
        for c in text.chars() {
            let letter = c.is_alphanumeric();
            // A word starts at a space, and where letters turn into punctuation or back (not
            // at its first letter, after the space).
            let started = words.last().is_some_and(|w| w.trim().is_empty());
            if c == ' ' || letters.is_none() || (!started && letters != Some(letter)) {
                words.push(String::new());
            }
            letters = Some(letter);
            if let Some(w) = words.last_mut() {
                w.push(c);
            }
        }
        let mut out = Vec::new();
        for w in words {
            let mut parts: Vec<String> =
                w.bytes().map(|b| self.chars[b as usize].to_string()).collect();
            loop {
                let best = parts
                    .windows(2)
                    .enumerate()
                    .filter_map(|(i, p)| {
                        self.merges.get(&(p[0].clone(), p[1].clone())).map(|&r| (r, i))
                    })
                    .min();
                let Some((_, i)) = best else { break };
                let joined = parts.remove(i + 1);
                parts[i].push_str(&joined);
            }
            out.extend(parts.iter().filter_map(|p| self.ids.get(p).copied()));
        }
        out
    }

    /// The log-mel spectrogram of `samples` padded with silence to 30 s, `MELS` rows.
    fn spectrogram(&self, samples: &[f32]) -> Vec<f32> {
        let len = samples.len().min(FRAMES * HOP);
        let at = |i: isize| -> f32 {
            // Reflected at the start, as the reference's centred frames.
            let i = i.unsigned_abs();
            if i < len { samples[i] } else { 0.0 }
        };
        let bins = N_FFT / 2 + 1;
        // Frames past the sound are silence: not computed.
        let sounding = (len / HOP + 3).min(FRAMES);
        let floor = 1e-10f32.log10();
        let mut mel = vec![floor; MELS * FRAMES];
        let mut frame = [0.0f32; N_FFT];
        let mut power = vec![0.0f32; bins];
        for t in 0..sounding {
            let start = (t * HOP) as isize - (N_FFT / 2) as isize;
            for (n, s) in frame.iter_mut().enumerate() {
                *s = at(start + n as isize) * self.window[n];
            }
            for (k, p) in power.iter_mut().enumerate() {
                let (mut re, mut im) = (0.0, 0.0);
                for (n, &s) in frame.iter().enumerate() {
                    let (c, d) = self.turn[k * n % N_FFT];
                    re += s * c;
                    im -= s * d;
                }
                *p = re * re + im * im;
            }
            for (m, row) in self.filters.chunks_exact(bins).enumerate() {
                let e: f32 = row.iter().zip(&power).map(|(w, p)| w * p).sum();
                mel[m * FRAMES + t] = e.max(1e-10).log10();
            }
        }
        let max = mel.iter().copied().fold(floor, f32::max);
        for v in &mut mel {
            *v = (v.max(max - 8.0) + 4.0) / 4.0;
        }
        mel
    }

    fn token(&self, name: &str) -> Result<u32, String> {
        self.special.get(name).copied().ok_or_else(|| format!("the model has no {name}"))
    }

    /// The encoder's reading of the sound.
    fn encode_audio(&self, samples: &[f32]) -> Result<NdTensor<f32, 3>, String> {
        let mel = NdTensor::from_data([1, MELS, FRAMES], self.spectrogram(samples));
        let node = |n: &str| self.encoder.node_id(n).map_err(|e| e.to_string());
        let [audio] = self
            .encoder
            .run_n(
                vec![(node("input_features")?, mel.into())],
                [node("last_hidden_state")?],
                Some(options()),
            )
            .map_err(|e| e.to_string())?;
        audio.try_into().map_err(|e| format!("{e:?}"))
    }

    fn decoder_nodes(&self) -> Result<Decoder, String> {
        let node = |n: &str| self.decoder.node_id(n).map_err(|e| e.to_string());
        let mut nodes = Decoder {
            ids: node("input_ids")?,
            audio: node("encoder_hidden_states")?,
            cached: node("use_cache_branch")?,
            logits: node("logits")?,
            past_written: Vec::new(),
            present_written: Vec::new(),
            past_audio: Vec::new(),
            present_audio: Vec::new(),
        };
        for i in 0.. {
            if self.decoder.find_node(&format!("past_key_values.{i}.decoder.key")).is_none() {
                break;
            }
            for kv in ["key", "value"] {
                nodes.past_written.push(node(&format!("past_key_values.{i}.decoder.{kv}"))?);
                nodes.present_written.push(node(&format!("present.{i}.decoder.{kv}"))?);
                nodes.past_audio.push(node(&format!("past_key_values.{i}.encoder.{kv}"))?);
                nodes.present_audio.push(node(&format!("present.{i}.encoder.{kv}"))?);
            }
        }
        if nodes.past_written.is_empty() {
            return Err("the decoder has no cache".into());
        }
        Ok(nodes)
    }

    /// An empty cache entry per layer's key and value, for the first step.
    fn empty_cache(&self, nodes: &Decoder) -> Result<Vec<Value>, String> {
        let shape = self
            .decoder
            .node_info(nodes.past_written[0])
            .and_then(|i| i.shape())
            .ok_or("no cache shape")?;
        let fixed = |d: usize| match shape.get(d) {
            Some(&rten::Dimension::Fixed(n)) => Ok(n),
            _ => Err("the cache's shape is not fixed".to_string()),
        };
        let (heads, width) = (fixed(1)?, fixed(3)?);
        let empty = || NdTensor::<f32, 4>::zeros([1, heads, 0, width]).into();
        Ok(nodes.past_written.iter().map(|_| empty()).collect())
    }

    /// One step of the decoder: `tokens` after what it has `written`, hearing the audio's
    /// keys and values `heard` (empty at the `first` step, which makes them). The logits
    /// after each token, what is written with them in, and at the first step the audio's.
    #[allow(clippy::too_many_arguments)]
    fn step(
        &self,
        nodes: &Decoder,
        audio: &NdTensor<f32, 3>,
        tokens: &[u32],
        written: &[Value],
        heard: &[Value],
        first: bool,
    ) -> Result<Step, String> {
        let ids: Vec<i32> = tokens.iter().map(|&t| t as i32).collect();
        let mut inputs: Vec<(NodeId, ValueOrView)> = vec![
            (nodes.ids, NdTensor::from_data([1, ids.len()], ids).into()),
            (nodes.audio, audio.view().into()),
            (nodes.cached, NdTensor::from([!first as i32]).into()),
        ];
        inputs.extend(nodes.past_written.iter().zip(written).map(|(&id, v)| (id, v.into())));
        inputs.extend(nodes.past_audio.iter().zip(heard).map(|(&id, v)| (id, v.into())));
        let mut outputs = vec![nodes.logits];
        outputs.extend_from_slice(&nodes.present_written);
        if first {
            outputs.extend_from_slice(&nodes.present_audio);
        }
        let mut result = self
            .decoder
            .run(inputs, &outputs, Some(options()))
            .map_err(|e| e.to_string())?
            .into_iter();
        let logits: NdTensor<f32, 3> =
            result.next().ok_or("no logits")?.try_into().map_err(|e| format!("{e:?}"))?;
        let written = result.by_ref().take(nodes.present_written.len()).collect();
        Ok((logits, written, result.collect()))
    }

    /// The words of `samples` (16 kHz mono, up to 30 s) in the language `lang` (`fr`), and the
    /// closest of `phrases` to them (not looked for if `keep` refuses the words).
    pub fn recognize(
        &self,
        samples: &[f32],
        lang: &str,
        phrases: &[String],
        keep: impl Fn(&str) -> bool,
    ) -> Result<Heard, String> {
        let end = self.token("<|startoftranscript|>")? - 1;
        let prompt = [
            self.token("<|startoftranscript|>")?,
            self.token(&format!("<|{lang}|>"))?,
            self.token("<|transcribe|>")?,
            self.token("<|notimestamps|>")?,
        ];
        let audio = self.encode_audio(samples)?;
        let nodes = self.decoder_nodes()?;

        // The words written freely, the most probable token each step.
        let mut written = self.empty_cache(&nodes)?;
        let mut audio_cache = self.empty_cache(&nodes)?;
        // The model's token for no speech, by its older name in this export.
        let silence = self.token("<|nocaptions|>").or_else(|_| self.token("<|nospeech|>"))?;
        let mut next = prompt.to_vec();
        let mut start = None;
        let mut out = Vec::new();
        let mut free = 0.0;
        let mut no_speech = 0.0;
        for step in 0..MAX_TOKENS {
            let (logits, after, made) =
                self.step(&nodes, &audio, &next, &written, &audio_cache, step == 0)?;
            written = after;
            if step == 0 {
                audio_cache = made;
            }
            let row = |i: usize| logits.view().slice((0, i)).iter().copied().collect::<Vec<f32>>();
            if step == 0 {
                let first = row(0);
                if let Some(&x) = first.get(silence as usize) {
                    no_speech = (x - log_sum(&first)).exp();
                }
            }
            let last = row(logits.size(1) - 1);
            // Text tokens and the end only; not the end as the very first.
            let (best, value) = last
                .iter()
                .enumerate()
                .take(end as usize + 1)
                .filter(|&(i, _)| !(step == 0 && i == end as usize))
                .max_by(|a, b| a.1.total_cmp(b.1))
                .ok_or("empty logits")?;
            free += value - log_sum(&last);
            if step == 0 {
                start = Some((last, Arc::new(written.clone())));
            }
            if best as u32 == end {
                break;
            }
            out.push(best as u32);
            next = vec![best as u32];
        }
        let bytes: Vec<u8> =
            out.iter().filter_map(|&t| self.words.get(t as usize)).flatten().copied().collect();
        let text = String::from_utf8_lossy(&bytes).trim().to_string();
        let mut heard = Heard { text, no_speech, phrase: None, gap: 0.0 };
        if !keep(&heard.text) {
            return Ok(heard);
        }
        let Some((row, written)) = start else { return Ok(heard) };
        let after_prompt = (row.as_slice(), written);
        if let Some((phrase, score)) =
            self.search(&nodes, &audio, &audio_cache, after_prompt, phrases, free, lang)?
        {
            heard.phrase = Some(phrase);
            heard.gap = free - score;
        }
        Ok(heard)
    }

    /// The most probable phrase and its log probability: a best-first search of the tree of
    /// the phrases' tokens (a step's probabilities only lower the score, so the first phrase
    /// reached is the best). `after_prompt`: the logits of the first token and what the decoder
    /// had written then.
    #[allow(clippy::too_many_arguments)]
    fn search(
        &self,
        nodes: &Decoder,
        audio: &NdTensor<f32, 3>,
        audio_cache: &[Value],
        after_prompt: (&[f32], Arc<Vec<Value>>),
        phrases: &[String],
        free: f32,
        lang: &str,
    ) -> Result<Option<(usize, f32)>, String> {
        let end = self.token("<|startoftranscript|>")? - 1;
        let mut tree = Tree { children: vec![BTreeMap::new()], leaf: vec![None] };
        // With and without a full stop, as the model writes either; Chinese and Japanese start
        // without the space too.
        let unspaced = matches!(lang, "zh" | "ja");
        for (i, phrase) in phrases.iter().enumerate() {
            let stops: &[&str] = if unspaced { &["", "。"] } else { &["", "."] };
            for stop in stops {
                let spaces: &[&str] = if unspaced { &["", " "] } else { &[" "] };
                for space in spaces {
                    let mut tokens = self.encode(&format!("{space}{phrase}{stop}"));
                    tokens.push(end);
                    tree.add(&tokens, i);
                }
            }
        }
        let floor = free - SEARCH_MARGIN;
        let mut open: Vec<Open> = Vec::new();
        let push = |open: &mut Vec<Open>,
                    node: usize,
                    score: f32,
                    row: &[f32],
                    written: Arc<Vec<Value>>| {
            let z = log_sum(row);
            for (&token, &child) in &tree.children[node] {
                let s = score + row.get(token as usize).map_or(f32::NEG_INFINITY, |x| x - z);
                if s >= floor {
                    let written = written.clone();
                    open.push(Open { score: s, node: child, token, written });
                }
            }
        };
        push(&mut open, 0, 0.0, after_prompt.0, after_prompt.1);
        let mut steps = 0;
        while let Some(k) = (0..open.len()).max_by(|&a, &b| open[a].score.total_cmp(&open[b].score))
        {
            let Open { score, node, token, written } = open.swap_remove(k);
            if let Some(phrase) = tree.leaf[node] {
                return Ok(Some((phrase, score)));
            }
            steps += 1;
            if steps > SEARCH_STEPS {
                break;
            }
            let (logits, after, _) =
                self.step(nodes, audio, &[token], &written, audio_cache, false)?;
            let row: Vec<f32> = logits.view().slice((0, 0)).iter().copied().collect();
            push(&mut open, node, score, &row, Arc::new(after));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Instant;

    use stealth_i18n::Language;

    use super::*;
    use crate::crew_orders::Role;
    use crate::voice_command::orders::{self, Phrases};

    /// The samples of a 16 kHz mono 16-bit WAV file.
    fn wav(path: &Path) -> Vec<f32> {
        let b = std::fs::read(path).expect("a recording");
        let at = b.windows(4).position(|w| w == b"data").expect("its samples") + 8;
        let (samples, _) = b[at..].as_chunks::<2>();
        samples.iter().map(|&s| i16::from_le_bytes(s) as f32 / 32768.0).collect()
    }

    /// With the model and recordings at hand: `SM89_SPEECH_MODEL` its folder,
    /// `SM89_SPEECH_WAVS` a folder of `<language>-<message id>.wav` (an order's line said)
    /// and `<language>-<anything else>.wav` (no order).
    /// `cargo test --lib speech_model -- --ignored --nocapture`
    #[test]
    #[ignore = "needs the speech model and recordings"]
    fn speech_model_recognizes_the_orders() {
        let dir = |var: &str| PathBuf::from(std::env::var_os(var).expect(var));
        let model = Whisper::load(&dir("SM89_SPEECH_MODEL")).expect("the model");
        let (mut orders_said, mut right, mut others, mut taken) = (0, 0, 0, 0);
        let mut times = Vec::new();
        for folder in std::env::split_paths(&dir("SM89_SPEECH_WAVS")) {
            let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
                .expect("the folder")
                .flatten()
                .map(|e| e.path())
                .collect();
            files.sort();
            for file in files {
                let name = file.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
                let Some((code, id)) = name.split_once('-') else { continue };
                let lang = Language::parse(code).expect("a language");
                let phrases = Phrases::new(lang, Some(Role::Wso));
                let start = Instant::now();
                let heard = model
                    .recognize(&wav(&file), code, &phrases.text, orders::is_speech)
                    .expect("recognized");
                times.push(start.elapsed());
                // An order is said under the key, the rest overheard.
                let is_order = phrases.orders.iter().flatten().any(|o| o.id() == id);
                let picked = heard.phrase.filter(|&k| {
                    let (gap, no_speech) = (heard.gap, heard.no_speech);
                    !phrases.taken(k, &heard.text, gap, no_speech, is_order).is_empty()
                });
                let said = |k: usize| phrases.orders[k].iter().any(|o| o.id() == id);
                if is_order {
                    orders_said += 1;
                    if picked.is_some_and(said) {
                        right += 1;
                        continue;
                    }
                } else {
                    others += 1;
                    if picked.is_none() {
                        continue;
                    }
                    taken += 1;
                }
                println!(
                    "{name}: heard {:?}, phrase {:?}, gap {:.1}, taken {}",
                    heard.text,
                    heard.phrase.map(|k| &phrases.text[k]),
                    heard.gap,
                    picked.is_some()
                );
            }
        }
        times.sort();
        println!(
            "orders {right}/{orders_said}, others taken {taken}/{others}, median {:?}, max {:?}",
            times[times.len() / 2],
            times[times.len() - 1]
        );
        assert!(right * 100 >= orders_said * 95, "{right}/{orders_said}");
        assert!(taken * 100 <= others * 5, "{taken}/{others}");
    }
}
