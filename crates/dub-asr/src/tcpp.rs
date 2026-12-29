//! Распознаватель на transcribe.cpp для `AsrEngine` (`dub_tcpp`): модель берётся из кэша процесса при первом
//! распознавании, слова режутся на реплики как у остальных движков.

pub use dub_tcpp::{
    asr_options::AsrOptions, metadata::{DeviceKey, EngineRef},
    chosen, detect_language, engine_dir, helper_path, installed, knows, model, model_path, shared, unload, vad_probabilities, Build, Download,
    Helper, LangGuess, Model, TcppAsr, TcppStream, ARCHIVE, LANGID, LANGID_MIN_SAMPLES, LIBRARY, MODELS, VAD,
};

use crate::{segment_words, AsrEngine, AsrError, Segment, SpeakerSegment, Turn, Word, SEG_MAX_DUR, SEG_MAX_GAP};
use std::path::{Path, PathBuf};
use dub_tcpp::asr_options::Transcript;

#[cfg(test)]
mod device_tests;

#[derive(Clone, Debug)]
pub struct Target {
    pub build: Build,
    pub expected_sha: String,
    pub device: DeviceKey,
}

impl Target {
    fn open<T>(
        &self, dir: &Path, model: &Path,
        load: impl FnOnce(&EngineRef<'_>, &Path, Option<&DeviceKey>) -> Result<T, String>,
    ) -> Result<T, String> {
        let key = &self.device;
        if key.kind.trim().is_empty() || key.kind == "accel" || key.uuid.iter().chain(&key.id).any(|s| s.trim().is_empty()) {
            return Err(format!("transcribe.cpp: invalid ASR device: {key:?}"));
        }
        let engine = EngineRef { engine_dir: dir, build: self.build, expected_sha: &self.expected_sha };
        load(&engine, model, Some(key))
    }

    pub(crate) fn helper<T>(
        &self, root: &Path, helper: &Helper, pcm: &[f32],
        probe: impl FnOnce(&Path, Build, &str) -> Result<dub_tcpp::ReleaseProbe, String>,
        run: impl FnOnce(&Path, &Path, &[f32]) -> Result<T, String>,
    ) -> Result<T, String> {
        // Stable helpers force BACKEND_CPU and cannot bind a particular handle.
        if self.device.kind != "cpu" || self.device.uuid.is_some() || self.device.id.is_some() {
            return Err(format!("transcribe.cpp {}: dub-tcpp only supports an explicit CPU helper without UUID or id", helper.id));
        }
        let dir = engine_dir(root, self.build);
        let release = probe(&dir, self.build, &self.expected_sha)?;
        if release.metadata_only {
            return Err(format!("transcribe.cpp {}: dub-tcpp has no selected helper API for {}", helper.id, release.version));
        }
        run(&dir, &helper_path(root, helper), pcm)
    }
}

fn engine_err(e: String) -> AsrError {
    AsrError::Parakeet(e)
}

fn ours(words: Vec<dub_tcpp::Word>) -> Vec<Word> {
    words.into_iter().map(|w| Word { word: w.word, start: w.start, end: w.end }).collect()
}

/// Распознаватель задачи: берёт модель из кэша процесса при первом распознавании (студия строит его до того, как
/// знает, понадобится ли он).
pub struct TcppEngine {
    engine_dir: PathBuf,
    model: PathBuf,
    target: Option<Target>,
    selected: Option<TcppAsr>,
    vocabulary: Vec<String>,
}

impl TcppEngine {
    pub fn new(models_root: &Path, build: Build, m: &Model) -> TcppEngine {
        TcppEngine {
            engine_dir: engine_dir(models_root, build), model: model_path(models_root, m),
            target: None, selected: None, vocabulary: Vec::new(),
        }
    }

    pub fn new_selected(models_root: &Path, target: Target, m: &Model) -> Self {
        let build = target.build;
        Self { target: Some(target), ..Self::new(models_root, build, m) }
    }

    pub fn with_vocabulary(mut self, vocabulary: Vec<String>) -> Result<Self, String> {
        if self.target.is_none() && !vocabulary.is_empty() {
            return Err("transcribe.cpp: vocabulary requires a selected recogniser".into());
        }
        self.vocabulary = vocabulary;
        Ok(self)
    }

    pub fn stream(&self, options: &AsrOptions) -> Result<TcppStream, String> {
        if !self.vocabulary.is_empty() || !options.vocabulary.is_empty() {
            return Err("transcribe.cpp: vocabulary requires offline recognition".into());
        }
        match &self.target {
            Some(target) => target.open(&self.engine_dir, &self.model, |engine, model, key| {
                TcppStream::new_selected(engine, model, key, options)
            }),
            None if options.buffered.is_some() => {
                Err("transcribe.cpp: legacy stream does not accept buffered context".into())
            }
            None => TcppStream::new(&self.engine_dir, &self.model, options.language.as_deref().unwrap_or("auto")),
        }
    }

    fn recognise<T>(
        &mut self, lang: &str,
        run: impl FnOnce(&mut TcppAsr, Option<&AsrOptions>) -> Result<T, String>,
    ) -> Result<T, String> {
        if let Some(target) = &self.target {
            let asr = match &mut self.selected {
                Some(asr) => asr,
                slot @ None => slot.insert(target.open(&self.engine_dir, &self.model, TcppAsr::load_selected)?),
            };
            let options = AsrOptions { language: Some(lang.into()), vocabulary: self.vocabulary.clone(), buffered: None };
            return run(asr, Some(&options));
        }
        let asr = shared(&self.engine_dir, &self.model)?;
        let mut guard = asr.lock().unwrap_or_else(|e| e.into_inner());
        run(&mut guard, None)
    }

    fn words(&mut self, pcm: &[f32], lang: &str) -> Result<Vec<Word>, AsrError> {
        self.recognise(lang, |asr, options| match options {
            Some(options) => asr.transcribe(pcm, options).and_then(timed_words),
            None => asr.words(pcm, lang),
        }).map(ours).map_err(engine_err)
    }
}

fn timed_words(result: Transcript) -> Result<Vec<dub_tcpp::Word>, String> {
    if result.words.is_empty() && !result.text.trim().is_empty() {
        return Err(format!("transcribe.cpp: no word timestamps ({:?})", result.timing));
    }
    Ok(result.words)
}

fn batches(
    pieces: &[&[f32]], options: &AsrOptions,
    mut run: impl FnMut(&[&[f32]], &AsrOptions) -> Result<Vec<Result<Transcript, String>>, String>,
) -> Result<Vec<Result<Transcript, String>>, String> {
    let mut results = Vec::with_capacity(pieces.len());
    for group in pieces.chunks(16) {
        let batch = run(group, options)?;
        if batch.len() != group.len() {
            return Err(format!("transcribe.cpp: expected {} answers, got {}", group.len(), batch.len()));
        }
        results.extend(batch);
    }
    Ok(results)
}

impl TcppEngine {
    fn many<T>(
        &mut self, files: &[PathBuf], lang: &str,
        selected: impl Fn(Transcript) -> Result<T, String>, legacy: impl Fn(Vec<dub_tcpp::Word>) -> T,
    ) -> Vec<Result<T, AsrError>> {
        let loaded: Vec<Result<Vec<f32>, AsrError>> = files.iter().map(|f| crate::load_wav_16k_mono(f).map(|(pcm, _)| pcm)).collect();
        let ok: Vec<&[f32]> = loaded.iter().filter_map(|r| r.as_ref().ok().map(Vec::as_slice)).collect();
        let heard = self.recognise(lang, |asr, options| match options {
            Some(options) => batches(&ok, options, |group, options| asr.transcribe_batch(group, options))
                .map(|batch| batch.into_iter().map(|item| item.and_then(&selected)).collect::<Vec<_>>()),
            None => asr.words_batch(&ok, lang).map(|batch| batch.into_iter().map(|item| item.map(&legacy)).collect()),
        });
        let mut heard = match heard {
            Ok(h) => h.into_iter(),
            Err(e) => return files.iter().map(|_| Err(engine_err(e.clone()))).collect(),
        };
        loaded
            .into_iter()
            .map(|r| r.and_then(|_| heard.next().expect("one answer per loaded file").map_err(engine_err)))
            .collect()
    }
}

impl AsrEngine for TcppEngine {
    fn transcribe_many(&mut self, files: &[PathBuf], lang: &str) -> Vec<Result<String, AsrError>> {
        self.many(files, lang, |result| Ok(result.text), |words| crate::join_text(words.iter().map(|w| w.word.as_str())))
    }

    fn transcribe_many_words(&mut self, files: &[PathBuf], lang: &str) -> Vec<Result<Vec<Word>, AsrError>> {
        self.many(files, lang, |result| timed_words(result).map(ours), ours)
    }

    fn transcribe(&mut self, wav: &Path, lang: &str) -> Result<Vec<Segment>, AsrError> {
        let (pcm, _) = crate::load_wav_16k_mono(wav)?;
        Ok(segment_words(&self.words(&pcm, lang)?, SEG_MAX_GAP, SEG_MAX_DUR))
    }

    fn transcribe_turns(&mut self, wav: &Path, turns: &[Turn], lang: &str) -> Result<Vec<SpeakerSegment>, AsrError> {
        let (pcm, _) = crate::load_wav_16k_mono(wav)?;
        let mut out = Vec::new();
        for t in turns {
            let a = (t.start * 16_000.0) as usize;
            let b = ((t.end * 16_000.0) as usize).min(pcm.len());
            if b <= a || b - a < 3_200 {
                continue;
            }
            for s in segment_words(&self.words(&pcm[a..b], lang)?, SEG_MAX_GAP, SEG_MAX_DUR) {
                out.push(SpeakerSegment { start: t.start + s.start, end: t.start + s.end, text: s.text, speaker: t.speaker });
            }
        }
        Ok(out)
    }
}

/// Whether `model` must be told the language (Nemotron 3.5 told none loses the first word of a recording): under
/// «auto» it needs the language id ([`LANGID`]) on the transcribe.cpp build it runs on.
pub fn told_the_language(model: &Model) -> bool {
    model.id == "nemotron"
}

/// The language of `model` VoxLingua107 hears in 16 kHz mono speech, chosen among the model's languages: None for
/// speech shorter than the detector takes (the model then finds the language itself).
pub fn heard_language(models_root: &Path, build: Build, model: &Model, pcm16k: &[f32]) -> Result<Option<String>, String> {
    hear(model, pcm16k, |head, allowed| {
        detect_language(&engine_dir(models_root, build), &helper_path(models_root, &LANGID), head, allowed)
    })
}

pub fn detect_language_selected(root: &Path, target: &Target, pcm: &[f32], allowed: &[&str]) -> Result<LangGuess, String> {
    if pcm.len() < LANGID_MIN_SAMPLES {
        return Err("transcribe.cpp langid: input too short".into());
    }
    target.helper(root, &LANGID, pcm, dub_tcpp::probe_release, |dir, path, samples| detect_language(dir, path, samples, allowed))
}

pub fn heard_language_selected(root: &Path, target: &Target, model: &Model, pcm: &[f32]) -> Result<Option<String>, String> {
    hear(model, pcm, |head, allowed| detect_language_selected(root, target, head, allowed))
}

fn hear(
    model: &Model, pcm16k: &[f32],
    detect: impl FnOnce(&[f32], &[&str]) -> Result<LangGuess, String>,
) -> Result<Option<String>, String> {
    if pcm16k.len() < LANGID_MIN_SAMPLES {
        return Ok(None);
    }
    let head = &pcm16k[..pcm16k.len().min(acpp_server::language::LANGUAGE_ID_SECS * 16_000)];
    // among the model's own languages: two seconds of Russian are heard as Belarusian sooner than as Russian
    let guess = detect(head, model.languages)?;
    let Some((code, p)) = guess.ranked.into_iter().next() else {
        return Ok(None);
    };
    if knows(model, &code) {
        tracing::info!("recognition: {} is told {code}, heard by VoxLingua107 ({p:.2})", model.name);
        Ok(Some(code))
    } else {
        tracing::info!("recognition: VoxLingua107 hears {code} ({p:.2}), which {} does not know; it finds the language itself", model.name);
        Ok(None)
    }
}

/// The recogniser of `model` for a job: a model that must be told the language is told under «auto» the one heard in
/// the job's first recording long enough to hear it, and that one for the rest of the job; any other is `inner` itself.
pub fn with_heard_language(inner: Box<dyn AsrEngine>, models_root: &Path, build: Build, model: &'static Model) -> Box<dyn AsrEngine> {
    let root = models_root.to_path_buf();
    wrap_language(inner, model, move |pcm| heard_language(&root, build, model, pcm))
}

/// The helper route is independent of the recogniser's target.
pub fn with_heard_language_selected(inner: Box<dyn AsrEngine>, root: &Path, helper: Target, model: &'static Model) -> Box<dyn AsrEngine> {
    let root = root.to_path_buf();
    wrap_language(inner, model, move |pcm| heard_language_selected(&root, &helper, model, pcm))
}

fn wrap_language(
    inner: Box<dyn AsrEngine>, model: &Model, detect: impl Fn(&[f32]) -> Result<Option<String>, String> + 'static,
) -> Box<dyn AsrEngine> {
    if !told_the_language(model) {
        return inner;
    }
    Box::new(HeardLanguage { inner, detect, heard: None })
}

struct HeardLanguage<F> {
    inner: Box<dyn AsrEngine>,
    detect: F,
    heard: Option<String>,
}

impl<F: Fn(&[f32]) -> Result<Option<String>, String>> HeardLanguage<F> {
    fn language(&mut self, wav: &Path, lang: &str) -> Result<String, AsrError> {
        if !(lang.is_empty() || lang == "auto") {
            return Ok(lang.to_string());
        }
        if self.heard.is_none() {
            let (pcm, _) = crate::load_wav_16k_mono_head(wav, Some(acpp_server::language::LANGUAGE_ID_SECS))?;
            self.heard = (self.detect)(&pcm).map_err(engine_err)?;
        }
        Ok(self.heard.clone().unwrap_or_else(|| "auto".into()))
    }
}

impl<F: Fn(&[f32]) -> Result<Option<String>, String>> AsrEngine for HeardLanguage<F> {
    fn transcribe(&mut self, wav: &Path, lang: &str) -> Result<Vec<Segment>, AsrError> {
        let lang = self.language(wav, lang)?;
        self.inner.transcribe(wav, &lang)
    }

    fn transcribe_turns(&mut self, wav: &Path, turns: &[Turn], lang: &str) -> Result<Vec<SpeakerSegment>, AsrError> {
        let lang = self.language(wav, lang)?;
        self.inner.transcribe_turns(wav, turns, &lang)
    }

    fn transcribe_many(&mut self, files: &[PathBuf], lang: &str) -> Vec<Result<String, AsrError>> {
        match files.first().map(|f| self.language(f, lang)).transpose() {
            Ok(told) => self.inner.transcribe_many(files, told.as_deref().unwrap_or(lang)),
            Err(e) => files.iter().map(|_| Err(engine_err(e.to_string()))).collect(),
        }
    }

    fn transcribe_many_words(&mut self, files: &[PathBuf], lang: &str) -> Vec<Result<Vec<Word>, AsrError>> {
        match files.first().map(|f| self.language(f, lang)).transpose() {
            Ok(told) => self.inner.transcribe_many_words(files, told.as_deref().unwrap_or(lang)),
            Err(e) => files.iter().map(|_| Err(engine_err(e.to_string()))).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// A recogniser that keeps the languages it is told.
    pub(super) struct Told(pub(super) Arc<Mutex<Vec<String>>>);

    impl AsrEngine for Told {
        fn transcribe(&mut self, _: &Path, lang: &str) -> Result<Vec<Segment>, AsrError> {
            self.0.lock().unwrap().push(lang.to_string());
            Ok(Vec::new())
        }
        fn transcribe_turns(&mut self, _: &Path, _: &[Turn], lang: &str) -> Result<Vec<SpeakerSegment>, AsrError> {
            self.0.lock().unwrap().push(lang.to_string());
            Ok(Vec::new())
        }
    }

    pub(super) fn wav(dir: &Path, secs: f32) -> PathBuf {
        let path = dir.join(format!("{secs}.wav"));
        let spec = hound::WavSpec { channels: 1, sample_rate: 16_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(&path, spec).unwrap();
        for _ in 0..(secs * 16_000.0) as usize {
            w.write_sample(0i16).unwrap();
        }
        w.finalize().unwrap();
        path
    }

    fn nemotron(told: &Arc<Mutex<Vec<String>>>) -> Box<dyn AsrEngine> {
        with_heard_language(Box::new(Told(told.clone())), Path::new("no-models-here"), Build::Cpu, model("nemotron").unwrap())
    }

    #[test]
    fn a_chosen_language_reaches_the_model_as_it_is() {
        let dir = std::env::temp_dir().join("dub-asr-heard-chosen");
        std::fs::create_dir_all(&dir).unwrap();
        let told = Arc::new(Mutex::new(Vec::new()));
        nemotron(&told).transcribe(&wav(&dir, 3.0), "ru").unwrap();
        assert_eq!(*told.lock().unwrap(), ["ru"]);
    }

    #[test]
    fn speech_too_short_to_hear_leaves_the_model_to_find_its_language() {
        let dir = std::env::temp_dir().join("dub-asr-heard-short");
        std::fs::create_dir_all(&dir).unwrap();
        let told = Arc::new(Mutex::new(Vec::new()));
        let mut asr = nemotron(&told);
        asr.transcribe(&wav(&dir, 0.25), "auto").unwrap();
        asr.transcribe_turns(&wav(&dir, 0.3), &[], "").unwrap();
        assert_eq!(*told.lock().unwrap(), ["auto", "auto"]);
    }

    #[test]
    fn a_model_that_finds_its_language_is_not_wrapped() {
        let dir = std::env::temp_dir().join("dub-asr-heard-own");
        std::fs::create_dir_all(&dir).unwrap();
        let told = Arc::new(Mutex::new(Vec::new()));
        let mut asr = with_heard_language(Box::new(Told(told.clone())), Path::new("no-models-here"), Build::Cpu, model("parakeet-v3").unwrap());
        asr.transcribe(&wav(&dir, 3.0), "auto").unwrap();
        assert_eq!(*told.lock().unwrap(), ["auto"]);
    }

    /// DUB_ASR_MODELS: a models folder with the transcribe.cpp build DUB_ASR_BUILD (cpu, cuda, cuda12 or vulkan) and the language
    /// id; DUB_ASR_WAV: speech; DUB_ASR_LANG: its language. Nemotron is told it under «auto».
    #[test]
    #[ignore]
    fn nemotron_under_auto_is_told_the_language_it_hears() {
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
        let build = match env("DUB_ASR_BUILD").as_str() {
            "cpu" => Build::Cpu,
            "cuda" => Build::Cuda,
            "cuda12" => Build::Cuda12,
            "vulkan" => Build::Vulkan,
            other => panic!("DUB_ASR_BUILD={other}"),
        };
        let told = Arc::new(Mutex::new(Vec::new()));
        let mut asr = with_heard_language(Box::new(Told(told.clone())), Path::new(&env("DUB_ASR_MODELS")), build, model("nemotron").unwrap());
        let wav = PathBuf::from(env("DUB_ASR_WAV"));
        asr.transcribe(&wav, "auto").unwrap();
        asr.transcribe_many(&[wav], "auto");
        let lang = env("DUB_ASR_LANG");
        assert_eq!(*told.lock().unwrap(), [lang.clone(), lang], "the language is heard once and kept for the job");
    }
}

