//! The server's config file (app/server/README.md, «Config» and «Model entries»): what the studio writes before it
//! starts the process.

use crate::AcppError;
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Cuda,
    Vulkan,
    Cpu,
    /// Apple's GPU on a Mac.
    Metal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Offline,
    Streaming,
}

/// One model of the server. `id` is what a request names; family, task and mode are always written out, as the server
/// guide asks.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModelEntry {
    pub id: String,
    pub family: String,
    pub path: PathBuf,
    pub task: String,
    pub mode: Mode,
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub load_options: Map<String, Value>,
    #[serde(flatten, serialize_with = "session_fields")]
    pub session_options: Map<String, Value>,
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub default_request_options: Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub busy_timeout_ms: Option<u64>,
    /// The rate of the PCM this model's speech deltas carry; the deltas themselves do not say it.
    #[serde(skip)]
    pub output_rate: Option<u32>,
}

// ModelEntry is also the registry equality key and supports public struct literals.
// Keep the preset identity in that key, but never send it as an engine option.
const PRESET: &str = "\0studio.haru.preset";

fn session_fields<S: Serializer>(session: &Map<String, Value>, serializer: S) -> Result<S::Ok, S::Error> {
    let mut fields = serializer.serialize_map(None)?;
    if let Some(preset) = session.get(PRESET) {
        let mut options = session.clone();
        options.remove(PRESET);
        fields.serialize_entry("session_options", &options)?;
        fields.serialize_entry("voice_presets", &preset["voices"])?;
    } else if !session.is_empty() {
        fields.serialize_entry("session_options", session)?;
    }
    fields.end()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplexProfile {
    Haru4bQ8_0,
    AmphionLive9bFp8,
}

impl DuplexProfile {
    pub fn input_rate(self) -> u32 {
        match self {
            Self::Haru4bQ8_0 => 24_000,
            Self::AmphionLive9bFp8 => 16_000,
        }
    }

    pub fn output_rate(self) -> u32 {
        match self {
            Self::Haru4bQ8_0 => 24_000,
            Self::AmphionLive9bFp8 => 48_000,
        }
    }

    pub fn input_hop(self) -> Option<usize> {
        match self {
            Self::Haru4bQ8_0 => Some(3200),
            Self::AmphionLive9bFp8 => None,
        }
    }
}

/// Independent installer pins, relative to the authorized package directory.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DuplexFilePin {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The owner supplies the digest implementation and allowlist, never the descriptor.
pub struct DuplexPackage<'a> {
    pub root: &'a Path,
    pub files: &'a [DuplexFilePin],
    pub sha256: &'a dyn Fn(&mut File) -> io::Result<[u8; 32]>,
}

fn invalid(why: &str) -> AcppError {
    AcppError::Protocol(format!("invalid duplex model: {why}"))
}

fn normalized(path: &str) -> bool {
    path.split('/').all(|part| !part.is_empty() && !part.ends_with(['.', ' ']) &&
        !part.contains(['\\', ':', '\0']))
}

impl DuplexPackage<'_> {
    fn checked(&self, pin: &DuplexFilePin) -> Result<PathBuf, AcppError> {
        if !normalized(&pin.path) || pin.bytes == 0 || !self.files.contains(pin) {
            return Err(invalid("unauthorized file or pin"));
        }
        let error = |e: io::Error| AcppError::Input { path: pin.path.clone(), why: e.to_string() };
        let root = self.root.canonicalize().map_err(error)?;
        let path = root.join(&pin.path);
        if path.canonicalize().map_err(error)? != path || !path.is_file() || path.to_str().is_none() {
            return Err(invalid("file outside the package or aliased"));
        }
        let mut file = File::open(&path).map_err(error)?;
        if file.metadata().map_err(error)?.len() != pin.bytes {
            return Err(invalid("file size mismatch"));
        }
        let digest = (self.sha256)(&mut file).map_err(error)?;
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        if hex != pin.sha256 {
            return Err(invalid("SHA-256 mismatch"));
        }
        Ok(path)
    }

    fn pin(&self, name: &str) -> Result<&DuplexFilePin, AcppError> {
        let mut matches = self.files.iter().filter(|pin| pin.path == name);
        let pin = matches.next().ok_or_else(|| invalid("missing installer pin"))?;
        if matches.next().is_some() {
            return Err(invalid("duplicate installer pin"));
        }
        Ok(pin)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Descriptor {
    schema_version: u32,
    family: String,
    thinker_root: String,
    perception_root: String,
    talker_root: String,
    frontend_contract: String,
    voice_ref: String,
    revisions: std::collections::BTreeMap<String, String>,
    files: Vec<DuplexFilePin>,
}

/// Retain this checked selection for explicit protocol opt-in. Install entry().clone() in ServerConfig.
#[derive(Clone, Debug)]
pub struct DuplexModel {
    entry: ModelEntry,
    profile: DuplexProfile,
    voice: Option<String>,
}

fn check_wave(path: &Path) -> Result<(), AcppError> {
    let wave = hound::WavReader::open(path).map_err(|e| invalid(&format!("voice WAV: {e}")))?;
    if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("wav")) ||
        wave.duration() == 0 || wave.spec().sample_rate == 0 {
        return Err(invalid("empty or invalid voice WAV"));
    }
    Ok(())
}

impl DuplexModel {
    pub fn entry(&self) -> &ModelEntry { &self.entry }
    pub fn profile(&self) -> DuplexProfile { self.profile }

    /// Optional (preset name, explicitly authorized relative WAV).
    pub fn haru_4b_q8_0(id: &str, package: &DuplexPackage<'_>, voice: Option<(&str, &str)>) -> Result<Self, AcppError> {
        let pin = package.pin("Haru-4B-Q8_0.gguf")?;
        let path = package.checked(pin)?;
        let mut magic = [0; 4];
        File::open(&path).and_then(|mut file| file.read_exact(&mut magic))
            .map_err(|e| invalid(&format!("Haru GGUF: {e}")))?;
        if &magic != b"GGUF" || id.trim().is_empty() {
            return Err(invalid("Haru GGUF or model id"));
        }
        let profile = DuplexProfile::Haru4bQ8_0;
        let mut entry = ModelEntry::new(id, "haru", &path, "s2s", Mode::Streaming);
        entry.output_rate = Some(profile.output_rate());
        entry.session_options.insert("haru.weight_type".into(), json!("native"));
        if let Some((name, wav)) = voice {
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) {
                return Err(invalid("voice preset name"));
            }
            let pin = package.pin(wav)?;
            let path = package.checked(pin)?;
            check_wave(&path)?;
            entry.session_options.insert(PRESET.into(), json!({
                "sha256": pin.sha256,
                "voices": { (name): { "voice_ref": { "type": "path", "path": path } } }
            }));
        }
        Ok(Self { entry, profile, voice: voice.map(|(name, _)| name.to_owned()) })
    }

    /// The owner pins the ASSETS v1 descriptor as well as its members. The pinned frontend
    /// contract is v5.1; Talker uses the bundle's fixed 10 ODE steps, not request options.
    pub fn amphionlive_9b_fp8(id: &str, package: &DuplexPackage<'_>, voice_ref: &str) -> Result<Self, AcppError> {
        const FAMILY: &str = "amphionlive_9b_fp8";
        let descriptor = package.pin("amphionlive.bundle.json")?;
        let path = package.checked(descriptor)?;
        let file = File::open(&path).map_err(|e| invalid(&e.to_string()))?;
        let bundle: Descriptor = serde_json::from_reader(file).map_err(|e| invalid(&e.to_string()))?;
        if id.trim().is_empty() || bundle.schema_version != 1 || bundle.family != FAMILY ||
            bundle.voice_ref != voice_ref || bundle.frontend_contract == voice_ref ||
            bundle.files.len() + 1 != package.files.len() || bundle.revisions.len() != 3 {
            return Err(invalid("ASSETS v1 identity, voice or member count"));
        }
        let mut roots = Vec::new();
        for (role, root) in [("thinker", bundle.thinker_root), ("perception", bundle.perception_root), ("talker", bundle.talker_root)] {
            let prefix = format!("{root}/");
            let folded = prefix.to_lowercase();
            if !normalized(&root) || roots.iter().any(|other: &String| other.starts_with(&folded) || folded.starts_with(other)) ||
                !bundle.revisions.get(role).is_some_and(|rev| !rev.trim().is_empty()) ||
                !bundle.files.iter().any(|pin| pin.path.starts_with(&prefix) &&
                    pin.path != voice_ref && pin.path != bundle.frontend_contract) {
                return Err(invalid("missing or overlapping source root or revision"));
            }
            roots.push(folded);
        }
        let mut seen = HashSet::from([descriptor.path.to_lowercase()]);
        for pin in &bundle.files {
            if !seen.insert(pin.path.to_lowercase()) {
                return Err(invalid("duplicate member"));
            }
            let member = package.checked(pin)?;
            if pin.path == voice_ref {
                check_wave(&member)?;
            }
        }
        for name in [&bundle.frontend_contract, &bundle.voice_ref] {
            if !bundle.files.iter().any(|pin| &pin.path == name) {
                return Err(invalid("missing frontend contract or voice"));
            }
        }
        let profile = DuplexProfile::AmphionLive9bFp8;
        let mut entry = ModelEntry::new(id, FAMILY, &path, "s2s", Mode::Streaming);
        entry.output_rate = Some(profile.output_rate());
        Ok(Self { entry, profile, voice: None })
    }

    pub(crate) fn validate(&self, config: &ServerConfig, request: &crate::LiveSpeechRequest) -> Result<(), AcppError> {
        let mut entries = config.models.iter().filter(|entry| entry.id == request.model);
        if entries.next() != Some(&self.entry) || entries.next().is_some() ||
            (self.profile == DuplexProfile::AmphionLive9bFp8 && config.backend != Backend::Cuda) ||
            request.sample_rate != self.profile.input_rate() ||
            (request.voice.is_some() && request.voice != self.voice) {
            return Err(invalid("configured entry, backend, rate or preset mismatch"));
        }
        Ok(())
    }
}

fn options(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

impl ModelEntry {
    fn new(id: &str, family: &str, path: &Path, task: &str, mode: Mode) -> ModelEntry {
        ModelEntry {
            id: id.to_string(),
            family: family.to_string(),
            path: path.to_path_buf(),
            task: task.to_string(),
            mode,
            load_options: Map::new(),
            session_options: Map::new(),
            default_request_options: Map::new(),
            busy_timeout_ms: None,
            output_rate: None,
        }
    }

    /// Higgs Audio v3 voice cloning (docs/models/higgs_audio_tts.md: route `clon`), streamed; its codec is 24 kHz mono.
    pub fn higgs_tts(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry { output_rate: Some(24_000), ..ModelEntry::new(id, "higgs_audio_tts", gguf, "clon", Mode::Streaming) }
    }

    /// Parakeet-TDT recognition of a whole file; long files switch to long-form windows past 30 s.
    pub fn parakeet_tdt(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry {
            session_options: options(json!({ "parakeet_tdt.offline_mode": "auto" })),
            ..ModelEntry::new(id, "parakeet_tdt", gguf, "asr", Mode::Offline)
        }
    }

    /// CrisperWhisper recognition of a whole file with word timestamps, in the cleaned (`intended`) transcription:
    /// `verbatim` writes numbers as words. `model` is the model's folder or GGUF.
    pub fn crisperwhisper(id: &str, model: &Path) -> ModelEntry {
        ModelEntry {
            default_request_options: options(json!({ "transcription_mode": "intended", "return_timestamps": true })),
            ..ModelEntry::new(id, "crisperwhisper", model, "asr", Mode::Offline)
        }
    }

    /// Nemotron 3.5 ASR recognition of a whole file, told its language as a locale (`ru-RU`); a recording longer
    /// than one encoder pass is cut at its quietest points by the model. `gguf` is the model's package or a
    /// transcribe.cpp GGUF.
    pub fn nemotron_asr(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry::new(id, "nemotron_asr", gguf, "asr", Mode::Offline)
    }

    /// GigaAM v4 or Multilingual v2 recognition of a whole file through the e2e head (punctuation and capitals), with
    /// word times (the model gives words only when asked); the Multilingual model takes the language per request
    /// (`language`: a code or `auto`). `gguf` is a transcribe.cpp GGUF.
    pub fn gigaam_asr(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry {
            default_request_options: options(json!({ "return_timestamps": true })),
            ..ModelEntry::new(id, "gigaam_asr", gguf, "asr", Mode::Offline)
        }
    }

    /// The same GigaAM checkpoint recognising live (`Server::live_asr`): the Zapformer encoder runs chunk by chunk
    /// with `future_context_ms` (160, 320 or 640) of look-ahead. A streaming Silero `vad` lets the server close
    /// segments itself; without one the request is one segment, ended by the client.
    pub fn gigaam_asr_live(id: &str, gguf: &Path, vad: Option<&Path>, future_context_ms: u32) -> ModelEntry {
        let mut session = options(json!({ "gigaam_asr.future_context_ms": future_context_ms.to_string() }));
        if let Some(vad) = vad {
            session.insert("gigaam_asr.vad_model_path".into(), json!(vad.to_string_lossy()));
        }
        ModelEntry { session_options: session, ..ModelEntry::new(id, "gigaam_asr", gguf, "asr", Mode::Streaming) }
    }

    /// Nemotron 3 Diarization of a whole file, up to eight speakers in the order they first speak. `model` is the
    /// model's package or the studios' `nemotron3_diar_v3.onnx`.
    pub fn nemotron_3_diar(id: &str, model: &Path) -> ModelEntry {
        ModelEntry::new(id, "nemotron_3_diar", model, "diar", Mode::Offline)
    }

    /// Supertonic 3 speech in its preset voices (request options voice_id, num_inference_steps, speed, seed),
    /// streamed at 44.1 kHz mono. `model` is the model's package or the studios' int8 export folder (onnx/,
    /// voice_styles/).
    pub fn supertonic(id: &str, model: &Path) -> ModelEntry {
        ModelEntry { output_rate: Some(44_100), ..ModelEntry::new(id, "supertonic", model, "tts", Mode::Streaming) }
    }

    /// Audio8 TTS (arktts DualAR, docs/models/audio8_tts.md): compact multilingual speech at 44.1 kHz mono, a phrase
    /// whole. `gguf` is the standalone package (Audio8-TTS-Realistic-Air). Task `tts`: with a reference and its
    /// transcript the model clones that voice, without one it speaks in its own (task `clon` refuses a request
    /// without a reference).
    pub fn audio8_tts(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry { output_rate: Some(44_100), ..ModelEntry::new(id, "audio8_tts", gguf, "tts", Mode::Streaming) }
    }

    /// HTDemucs 6-stem separation (family `htdemucs_6stems`, task `sep`): drums, bass, vocals, other, guitar and piano
    /// as the result's named audio outputs. `gguf` is the package's `htdemucs-6stems-f16.gguf`.
    pub fn htdemucs(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry::new(id, "htdemucs_6stems", gguf, "sep", Mode::Offline)
    }

    /// MuScriptor audio-to-MIDI (task `midi`): the MIDI file comes back as a `midi` artifact, or note-event JSON with
    /// request option `output_format: json`. `model` is the model's safetensors folder or its GGUF.
    pub fn muscriptor(id: &str, model: &Path) -> ModelEntry {
        ModelEntry::new(id, "muscriptor", model, "midi", Mode::Offline)
    }

    /// SheetSage2 score transcription (task `midi`): the score comes back as an artifact. `gguf` is yue2.cpp's head
    /// GGUF with the MERT GGUF of the same quant beside it (`SheetSage2-Q8_0.gguf` → `MERT-v2-FullSong-Q8_0.gguf`), or
    /// audio.cpp's self-contained package.
    pub fn sheetsage2(id: &str, gguf: &Path) -> ModelEntry {
        ModelEntry::new(id, "sheetsage2", gguf, "midi", Mode::Offline)
    }
}

/// The whole config. `port` is chosen by [`crate::Server::start`].
#[derive(Clone, Debug, PartialEq)]
pub struct ServerConfig {
    pub exe: PathBuf,
    pub backend: Backend,
    pub device: u32,
    pub threads: u32,
    pub models: Vec<ModelEntry>,
    /// Folder of the config file and the server's log.
    pub data_dir: PathBuf,
    /// The server's trace log (`--log --log-file`): every stage's timings, which slow the run; an error reaches the
    /// client in the answer either way.
    pub log: bool,
}

impl ServerConfig {
    pub(crate) fn json(&self, port: u16) -> Value {
        json!({
            "host": "127.0.0.1",
            "port": port,
            "backend": self.backend,
            "device": self.device,
            "threads": self.threads.max(1),
            "lazy_load": true,
            "max_loaded_models": 0,
            "log_request_body": false,
            "models": self.models,
        })
    }

    pub(crate) fn model(&self, id: &str) -> Option<&ModelEntry> {
        self.models.iter().find(|m| m.id == id)
    }

    pub fn config_path(&self) -> PathBuf {
        self.data_dir.join("audiocpp_server.json")
    }

    pub fn log_path(&self) -> PathBuf {
        self.data_dir.join("audiocpp_server.log")
    }

    /// The server's own output (its start, its errors), kept whether or not the trace log is on.
    pub fn output_path(&self) -> PathBuf {
        self.data_dir.join("audiocpp_server.out")
    }

    /// Where an error message takes the server's last words from.
    pub(crate) fn tail_path(&self) -> PathBuf {
        if self.log { self.log_path() } else { self.output_path() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_config_names_every_model_as_the_server_guide_asks() {
        let cfg = ServerConfig {
            exe: PathBuf::from("audiocpp_server.exe"),
            backend: Backend::Cuda,
            device: 0,
            threads: 8,
            models: vec![
                ModelEntry::higgs_tts("higgs", Path::new("m/higgs-q8_0/q8_0.gguf")),
                ModelEntry::parakeet_tdt("parakeet", Path::new("m/asr-gguf-parakeet-v3/parakeet-tdt-0.6b-v3-Q8_0.gguf")),
                ModelEntry::crisperwhisper("crisperwhisper", Path::new("m/crisperwhisper2-turbo")),
                ModelEntry::nemotron_asr("nemotron", Path::new("m/asr-gguf-nemotron/nemotron-3.5-asr-streaming-0.6b-Q8_0.gguf")),
                ModelEntry::htdemucs("htdemucs", Path::new("m/HTDemucs-6stems-GGUF/htdemucs-6stems-f16.gguf")),
                ModelEntry::muscriptor("muscriptor", Path::new("m/muscriptor")),
                ModelEntry::sheetsage2("sheetsage2", Path::new("m/sheetsage/SheetSage2-Q8_0.gguf")),
                ModelEntry::gigaam_asr("gigaam-v4", Path::new("m/asr-gguf-gigaam-v4/gigaam-v4-e2e-rnnt-Q6_K.gguf")),
            ],
            data_dir: PathBuf::from("d"),
            log: false,
        };
        let v = cfg.json(4321);
        assert_eq!(v["port"], 4321);
        assert_eq!(v["backend"], "cuda");
        assert_eq!(v["lazy_load"], true);
        let m = v["models"].as_array().unwrap();
        assert_eq!((m[0]["family"].as_str(), m[0]["task"].as_str(), m[0]["mode"].as_str()), (Some("higgs_audio_tts"), Some("clon"), Some("streaming")));
        assert!(m[0].get("output_rate").is_none(), "the rate is the client's, not a config key");
        assert_eq!(m[1]["session_options"]["parakeet_tdt.offline_mode"], "auto");
        assert_eq!(m[2]["default_request_options"]["transcription_mode"], "intended");
        assert_eq!(m[2]["default_request_options"]["return_timestamps"], true);
        assert!(m[1].get("default_request_options").is_none());
        assert_eq!((m[3]["family"].as_str(), m[3]["task"].as_str(), m[3]["mode"].as_str()), (Some("nemotron_asr"), Some("asr"), Some("offline")));
        assert_eq!((m[4]["family"].as_str(), m[4]["task"].as_str(), m[4]["mode"].as_str()), (Some("htdemucs_6stems"), Some("sep"), Some("offline")));
        assert_eq!((m[5]["family"].as_str(), m[5]["task"].as_str()), (Some("muscriptor"), Some("midi")));
        assert_eq!((m[6]["family"].as_str(), m[6]["task"].as_str()), (Some("sheetsage2"), Some("midi")));
        assert_eq!((m[7]["family"].as_str(), m[7]["mode"].as_str()), (Some("gigaam_asr"), Some("offline")));
        assert_eq!(m[7]["default_request_options"]["return_timestamps"], true, "without it the model gives no words");
    }
}
