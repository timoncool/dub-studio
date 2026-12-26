//! dub-sep — вокал/инструментал сепарация (порт dubengine/separate.py).
//! Движок: **Mel-Band Roformer voc_fv6-Q8_0** через
//! нативный сайдкар **BSRoformer.cpp** (C++/ggml, CUDA). Эталон интеграции — voiceclean.rs из
//! Higgs-Ultimate (CLI `<model.gguf> <in.wav> <out.wav>`, вход 44.1кГц, CREATE_NO_WINDOW, cwd=папка
//! движка ради ggml-DLL).
//!
//! CLI отдаёт ТОЛЬКО вокал-стем (в модели num_stems=1). Инструментал получаем как разницу
//! `mix − vocals` во временной области — выход сепаратора выровнен по семплам со входом (та же длина,
//! 44.1кГц), потому вычитание сэмпл-в-сэмпл корректно (стандартная практика для vocal-моделей).
//!
//! Интерфейс: `separate(mix_wav, out_dir) -> SepResult { vocals, instrumental }`. Обе дорожки —
//! WAV float32 44.1кГц, как выдаёт движок; downstream (analyze audio-context / рендер-фон) читает их
//! напрямую.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use dub_core::proc::target::{ChildTarget, Visibility};

pub mod asset;
mod wav;

#[derive(Debug, thiserror::Error)]
pub enum SepError {
    #[error("separation engine not found: {0}")]
    EngineMissing(PathBuf),
    #[error("separation model not found: {0}")]
    ModelMissing(PathBuf),
    #[error("engine start: {0}")]
    Spawn(String),
    /// Движок завершился с ошибкой: код выхода и хвост его вывода.
    #[error("the engine failed (exit code {code:?}): {tail}")]
    EngineFailed { code: Option<i32>, tail: String },
    #[error("the engine made no vocal stem: {0}")]
    NoOutput(PathBuf),
    #[error("audio I/O: {0}")]
    Wav(String),
    /// A build for a graphics card ran on the processor: ggml found no device it could use.
    #[error("the engine's GPU build ran on the CPU: {0}")]
    FellBackToCpu(String),
}

impl SepError {
    /// Стабильный код ошибки (аргументы — поля варианта).
    pub fn code(&self) -> &'static str {
        match self {
            SepError::EngineMissing(_) => "sep_engine_missing",
            SepError::ModelMissing(_) => "sep_model_missing",
            SepError::Spawn(_) => "sep_spawn",
            SepError::EngineFailed { .. } => "sep_engine_failed",
            SepError::NoOutput(_) => "sep_no_output",
            SepError::Wav(_) => "sep_audio_io",
            SepError::FellBackToCpu(_) => "sep_fell_back_to_cpu",
        }
    }
}

/// Результат сепарации: пути к вокалу и инструменталу (оба WAV, 44.1кГц).
#[derive(Debug, Clone)]
pub struct SepResult {
    pub vocals: PathBuf,
    pub instrumental: PathBuf,
}

/// Сайдкар-CLI движка. Рядом лежат библиотеки ggml: на Windows их подхватывает загрузчик из cwd движка, на
/// Linux — LD_LIBRARY_PATH запуска (RUNPATH сборки указывает на каталог её CI).
#[cfg(windows)]
pub const ENGINE_CLI_FILE: &str = "bs_roformer-cli.exe";
#[cfg(not(windows))]
pub const ENGINE_CLI_FILE: &str = "bs_roformer-cli";
/// GGUF-модель вокал-сепарации по умолчанию (Mel-Band Roformer voc_fv6, Q8_0).
pub const MODEL_FILE: &str = "voc_fv6-Q8_0.gguf";

/// Резолв каталога движка: env DUB_STUDIO_BSROFORMER_DIR, иначе <repo>/tools/bsroformer.
pub fn engine_dir(repo_root: &Path) -> PathBuf {
    std::env::var("DUB_STUDIO_BSROFORMER_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("tools").join("bsroformer"))
}

/// Каталог CPU-сборки движка (без CUDA): <repo>/tools/bsroformer-cpu.
pub fn engine_dir_cpu(repo_root: &Path) -> PathBuf {
    repo_root.join("tools").join("bsroformer-cpu")
}

/// Путь к CLI движка под backend: "cpu" -> bsroformer-cpu, иначе (gpu) -> bsroformer. БЕЗ тихой
/// подмены backend — возвращаем ровно путь выбранной сборки; отсутствие ловит пре-флайт и показывает
/// уведомление (а не молча считает без фона).
pub fn engine_cli(repo_root: &Path, backend: &str) -> PathBuf {
    let dir = if backend == "cpu" { engine_dir_cpu(repo_root) } else { engine_dir(repo_root) };
    dir.join(ENGINE_CLI_FILE)
}

/// The CLI of a build of the engine by its name (as `acpp_server::asset::Build` names builds): `cuda13` in
/// tools/bsroformer, `cuda12`, `vulkan` and `cpu` in tools/bsroformer-<build>.
pub fn engine_cli_of(repo_root: &Path, build: &str) -> PathBuf {
    let dir = if build == "cuda13" { engine_dir(repo_root) } else { repo_root.join("tools").join(format!("bsroformer-{build}")) };
    dir.join(ENGINE_CLI_FILE)
}

/// Резолв GGUF-модели: env DUB_STUDIO_BSROFORMER_MODEL, иначе <repo>/models/bsroformer/<MODEL_FILE>.
pub fn model_path(repo_root: &Path) -> PathBuf {
    std::env::var("DUB_STUDIO_BSROFORMER_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("models").join("bsroformer").join(MODEL_FILE))
}

/// Установлены ли обе части (движок + модель) — для UI/фейл-сейф в пайплайне.
pub fn is_installed(repo_root: &Path) -> bool {
    engine_dir(repo_root).join(ENGINE_CLI_FILE).is_file() && model_path(repo_root).is_file()
}

/// Каталог недописанной сепарации рядом с `out_dir`: `<out_dir>.part`. Готовый результат появляется
/// в `out_dir` только целиком (rename каталога), поэтому кэш по существованию стемов не видит обрыв.
pub fn part_dir(out_dir: &Path) -> PathBuf {
    let mut name = out_dir.file_name().map(|s| s.to_os_string()).unwrap_or_default();
    name.push(".part");
    out_dir.with_file_name(name)
}

/// Разделить mix (WAV 44.1кГц) на вокал + инструментал. `out_dir` — куда положить `vocals.wav` и
/// `instrumental.wav` (порт `separate.split` контракта). `cli` — путь к bs_roformer-cli.exe,
/// `model` — GGUF. Движок пишет вокал; инструментал считается как mix − vocals во времени.
pub fn separate(
    mix_wav: &Path,
    out_dir: &Path,
    cli: &Path,
    model: &Path,
) -> Result<SepResult, SepError> {
    separate_on(mix_wav, out_dir, cli, model, ChildTarget::Inherit)
}

pub fn separate_on(
    mix_wav: &Path,
    out_dir: &Path,
    cli: &Path,
    model: &Path,
    target: ChildTarget<'_>,
) -> Result<SepResult, SepError> {
    if !cli.is_file() {
        return Err(SepError::EngineMissing(cli.to_path_buf()));
    }
    if !model.is_file() {
        return Err(SepError::ModelMissing(model.to_path_buf()));
    }
    let engine = Separation::new(cli, model, target, Visibility::inherited())?;
    let part = part_dir(out_dir);
    if part.exists() {
        std::fs::remove_dir_all(&part)
            .map_err(|e| SepError::Wav(format!("remove {}: {e}", part.display())))?;
    }
    std::fs::create_dir_all(&part).map_err(|e| SepError::Wav(e.to_string()))?;
    if let Err(e) = separate_into(mix_wav, &part, &engine, &mut dub_core::proc::output) {
        let _ = std::fs::remove_dir_all(&part);
        return Err(e);
    }
    if out_dir.exists() {
        std::fs::remove_dir_all(out_dir)
            .map_err(|e| SepError::Wav(format!("remove {}: {e}", out_dir.display())))?;
    }
    std::fs::rename(&part, out_dir).map_err(|e| {
        SepError::Wav(format!("rename {} -> {}: {e}", part.display(), out_dir.display()))
    })?;
    Ok(SepResult {
        vocals: out_dir.join("vocals.wav"),
        instrumental: out_dir.join("instrumental.wav"),
    })
}

struct Separation<'a> {
    cli: &'a Path,
    model: &'a Path,
    target: ChildTarget<'a>,
    visibility: Visibility,
}

impl<'a> Separation<'a> {
    fn new(cli: &'a Path, model: &'a Path, target: ChildTarget<'a>, visibility: Visibility) -> Result<Self, SepError> {
        target.validate(&visibility).map_err(SepError::Spawn)?;
        let dir = cli.parent();
        let build = dir.and_then(Path::file_name).and_then(|s| s.to_str());
        let compatible = match target {
            ChildTarget::Inherit => true,
            ChildTarget::Cpu => is_cpu_build(cli),
            ChildTarget::Vulkan { .. } => build == Some("bsroformer-vulkan"),
            ChildTarget::Cuda { .. } => match build {
                Some("bsroformer" | "bsroformer-cuda12") => true,
                Some("bsroformer-cpu" | "bsroformer-vulkan") => false,
                _ => std::env::var_os("DUB_STUDIO_BSROFORMER_DIR").is_some_and(|d| dir == Some(Path::new(&d))),
            },
        };
        if !compatible {
            return Err(SepError::Spawn(format!("selected device incompatible with separation build {}", cli.display())));
        }
        Ok(Self { cli, model, target, visibility })
    }
}

type Execute<'a> = dyn FnMut(&mut Command) -> std::io::Result<Output> + 'a;

/// Сепарация в готовый пустой каталог `out_dir` (без атомарности — её даёт `separate`).
fn separate_into(
    mix_wav: &Path,
    out_dir: &Path,
    engine: &Separation<'_>,
    execute: &mut Execute<'_>,
) -> Result<SepResult, SepError> {
    let vocals = out_dir.join("vocals.wav");
    let instrumental = out_dir.join("instrumental.wav");

    // ДЛИННЫЙ файл (> SEP_WINDOW_GATE_SECS) — оконная сепарация: чтение целиком раздуло бы RAM
    // (4ч 44.1к stereo f32 ≈ 5ГБ на дорожку, а их тут три), окна с кроссфейдной сшивкой держат
    // память O(окна) при том же качестве (стыки в перекрытии, шов заглажен фейдом 1с).
    let (_, _, dur) = wav::probe(mix_wav).map_err(SepError::Wav)?;
    if dur > SEP_WINDOW_GATE_SECS {
        return separate_windowed(mix_wav, out_dir, engine, dur, execute);
    }

    run_cli(engine, mix_wav, &vocals, execute)?;
    if !vocals.is_file() {
        return Err(SepError::NoOutput(vocals));
    }

    // Инструментал = mix − vocals во временной области. Читаем оба, вычитаем сэмпл-в-сэмпл
    // (движок гарантирует ту же длину/частоту), пишем WAV float32.
    let mix = wav::read_f32(mix_wav).map_err(SepError::Wav)?;
    let voc = wav::read_f32(&vocals).map_err(SepError::Wav)?;
    let inst = subtract(mix, &voc);
    wav::write_f32(&instrumental, &inst).map_err(SepError::Wav)?;

    Ok(SepResult { vocals, instrumental })
}

/// Гейт оконной сепарации: до 30 мин whole-file проверен (22-мин эпизод многократно), длиннее — окна.
const SEP_WINDOW_GATE_SECS: f64 = 30.0 * 60.0;
/// Размер окна сепарации (сек) и перекрытие соседних окон; кроссфейд шва — в середине перекрытия.
const SEP_WIN_SECS: f64 = 20.0 * 60.0;
const SEP_OVERLAP_SECS: f64 = 6.0;
const SEP_CROSSFADE_SECS: f64 = 1.0;

/// Оконная сепарация длинного файла: окна SEP_WIN c перекрытием, каждый через CLI, стемы сшиваются
/// потоково (StreamWriter) с линейным кроссфейдом в середине перекрытия. Инструментал — вторым
/// оконным проходом mix − собранный vocals (память O(окна)).
fn separate_windowed(
    mix_wav: &Path,
    out_dir: &Path,
    engine: &Separation<'_>,
    dur: f64,
    execute: &mut Execute<'_>,
) -> Result<SepResult, SepError> {
    let (sr, ch, _) = wav::probe(mix_wav).map_err(SepError::Wav)?;
    let ch = ch.max(1);
    let vocals = out_dir.join("vocals.wav");
    let instrumental = out_dir.join("instrumental.wav");
    let f = |secs: f64| -> u32 { (secs * sr as f64).round() as u32 }; // сек -> фреймы
    let total_frames = f(dur);
    let n_win = ((dur / SEP_WIN_SECS).ceil() as usize).max(1);
    let cf = f(SEP_CROSSFADE_SECS) as usize;

    let mut out_voc = wav::StreamWriter::create(&vocals, sr, ch).map_err(SepError::Wav)?;
    // Хвост предыдущего окна для кроссфейда: интерливнутые сэмплы от точки (cut - CF/2) до конца окна.
    let mut carry: Vec<f32> = Vec::new();
    for i in 0..n_win {
        // Границы окна в фреймах: [g0, g1); первые окна тянут перекрытие влево.
        let grid0 = f(i as f64 * SEP_WIN_SECS);
        let g0 = if i == 0 { 0 } else { grid0.saturating_sub(f(SEP_OVERLAP_SECS)) };
        let g1 = f(((i + 1) as f64 * SEP_WIN_SECS).min(dur)).min(total_frames);
        let win_in = out_dir.join(format!("sep_win_{i}.wav"));
        let win_voc = out_dir.join(format!("sep_win_{i}_voc.wav"));
        let chunk = wav::read_f32_range(mix_wav, g0, g1 - g0).map_err(SepError::Wav)?;
        wav::write_f32(&win_in, &chunk).map_err(SepError::Wav)?;
        run_cli(engine, &win_in, &win_voc, execute)?;
        let voc = wav::read_f32(&win_voc).map_err(SepError::Wav)?;
        let _ = std::fs::remove_file(&win_in);
        let _ = std::fs::remove_file(&win_voc);
        let s = voc.data; // интерливнуто, локальный фрейм 0 == глобальный g0

        // Точка шва с ПРЕДЫДУЩИМ окном: cut_prev = grid0 - OV/2 (глобально). Пишем: кроссфейд
        // [cut-CF/2, cut+CF/2) из carry и текущего окна, затем тело до следующего шва (хвост -> carry).
        let to_local = |gframe: u32| -> usize { (gframe.saturating_sub(g0)) as usize * ch as usize };
        let body_start_local = if i == 0 {
            0
        } else {
            let cut = grid0 - f(SEP_OVERLAP_SECS / 2.0);
            let cf_start = to_local(cut).saturating_sub(cf * ch as usize / 2);
            // линейный кроссфейд carry (fade-out) x текущее окно (fade-in), длина = len(carry)
            let n = carry.len().min(s.len().saturating_sub(cf_start));
            let mut mixed = Vec::with_capacity(n);
            for k in 0..n {
                let t = k as f32 / n.max(1) as f32;
                mixed.push(carry[k] * (1.0 - t) + s[cf_start + k] * t);
            }
            out_voc.write(&mixed).map_err(SepError::Wav)?;
            cf_start + n
        };
        if i + 1 < n_win {
            // Тело до начала кроссфейд-зоны следующего шва; хвост от неё — в carry.
            let next_cut = f((i + 1) as f64 * SEP_WIN_SECS) - f(SEP_OVERLAP_SECS / 2.0);
            let tail_start = to_local(next_cut).saturating_sub(cf * ch as usize / 2).max(body_start_local);
            out_voc.write(&s[body_start_local..tail_start]).map_err(SepError::Wav)?;
            carry = s[tail_start..(tail_start + cf * ch as usize).min(s.len())].to_vec();
        } else {
            out_voc.write(&s[body_start_local..]).map_err(SepError::Wav)?;
        }
    }
    out_voc.finalize().map_err(SepError::Wav)?;

    // Инструментал = mix − vocals, окнами по 10 мин (без перекрытий — оба файла уже выровнены).
    let mut out_inst = wav::StreamWriter::create(&instrumental, sr, ch).map_err(SepError::Wav)?;
    let step = f(600.0);
    let mut pos: u32 = 0;
    while pos < total_frames {
        let n = step.min(total_frames - pos);
        let mut m = wav::read_f32_range(mix_wav, pos, n).map_err(SepError::Wav)?;
        let v = wav::read_f32_range(&vocals, pos, n).map_err(SepError::Wav)?;
        let k = m.data.len().min(v.data.len());
        for (o, vv) in m.data[..k].iter_mut().zip(&v.data[..k]) {
            *o -= *vv;
        }
        out_inst.write(&m.data).map_err(SepError::Wav)?;
        pos += n;
    }
    out_inst.finalize().map_err(SepError::Wav)?;
    Ok(SepResult { vocals, instrumental })
}

/// Разница двух дорожек: instrumental[n] = mix[n] − vocals[n]. Каналы/частота берутся из mix; если
/// длины расходятся (крайний случай), выравниваем по минимуму (хвост-остаток mix оставляем как есть).
fn subtract(mut mix: wav::Audio, voc: &wav::Audio) -> wav::Audio {
    let ch = mix.channels.max(1);
    let n = mix.data.len().min(voc.data.len());
    // Переиспользуем буфер mix на месте (был лишний mix.data.clone() на весь трек).
    for (o, v) in mix.data[..n].iter_mut().zip(&voc.data[..n]) {
        *o -= *v;
    }
    wav::Audio {
        sample_rate: mix.sample_rate,
        channels: ch,
        data: mix.data,
    }
}

/// A path the engine's narrow (ANSI) `argv` can carry: as it is when it is ASCII, otherwise its 8.3 short name on
/// Windows. A path that has no short name (8.3 names are off on its volume) is an error naming it, as the engine would
/// only say it cannot open the file. A file not made yet is its folder's short name plus its own ASCII name.
#[cfg(windows)]
fn engine_path(p: &Path) -> Result<PathBuf, SepError> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    if p.as_os_str().to_str().is_some_and(|s| s.is_ascii()) {
        return Ok(p.to_path_buf());
    }
    let short = |q: &Path| -> Option<PathBuf> {
        let wide: Vec<u16> = q.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let n = unsafe { windows_sys::Win32::Storage::FileSystem::GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u16; n as usize];
        let m = unsafe { windows_sys::Win32::Storage::FileSystem::GetShortPathNameW(wide.as_ptr(), buf.as_mut_ptr(), n) };
        (m != 0 && m < n).then(|| PathBuf::from(std::ffi::OsString::from_wide(&buf[..m as usize])))
    };
    let shortened = if p.exists() {
        short(p)
    } else {
        let name = p.file_name().filter(|n| n.to_str().is_some_and(|s| s.is_ascii()));
        match (p.parent().and_then(short), name) {
            (Some(dir), Some(name)) => Some(dir.join(name)),
            _ => None,
        }
    };
    match shortened {
        Some(s) if s.as_os_str().to_str().is_some_and(|s| s.is_ascii()) => Ok(s),
        _ => Err(SepError::Spawn(format!(
            "the separation engine cannot open {}: the path has letters outside ASCII and its volume gives no 8.3 short name; move the project or the models to a folder with a Latin name",
            p.display()
        ))),
    }
}

#[cfg(not(windows))]
fn engine_path(p: &Path) -> Result<PathBuf, SepError> {
    Ok(p.to_path_buf())
}

/// The last lines the engine wrote, stdout before stderr, with its «Error:» line first: that line names the cause.
fn engine_tail(stdout: &str, stderr: &str) -> String {
    let lines: Vec<&str> = stdout.lines().chain(stderr.lines()).map(str::trim).filter(|l| !l.is_empty()).collect();
    let error = lines.iter().rev().find(|l| l.starts_with("Error:")).copied();
    let mut tail: Vec<&str> = lines.iter().rev().filter(|l| Some(**l) != error).take(8).copied().collect();
    tail.reverse();
    error.into_iter().chain(tail).collect::<Vec<_>>().join(" | ")
}

/// Запустить сайдкар без окна консоли, cwd=папка движка (ради ggml-DLL), дождаться, проверить код.
/// Эталон — voiceclean.rs::run_cli из Higgs-Ultimate.
fn run_cli(engine: &Separation<'_>, input: &Path, output: &Path, execute: &mut Execute<'_>) -> Result<(), SepError> {
    let cli = engine.cli;
    // cwd меняем на папку движка (ради ggml-DLL), потому ВСЕ пути аргументов делаем абсолютными —
    // иначе относительный путь модели/входа резолвится от чужого cwd и «файл не найден».
    let abs = |p: &Path| -> PathBuf {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|c| c.join(p))
                .unwrap_or_else(|_| p.to_path_buf())
        }
    };
    let mut cmd = Command::new(abs(cli));
    engine.target.prepare(&mut cmd, &engine.visibility).map_err(SepError::Spawn)?;
    cmd.arg(engine_path(&abs(engine.model))?).arg(engine_path(&abs(input))?).arg(engine_path(&abs(output))?);
    if let Some(dir) = cli.parent() {
        cmd.current_dir(abs(dir));
        dub_core::proc::libraries_beside(&mut cmd, &abs(dir));
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let out = execute(&mut cmd).map_err(|e| SepError::Spawn(e.to_string()))?;
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        return Err(SepError::EngineFailed { code: out.status.code(), tail: engine_tail(&stdout, &stderr) });
    }
    let lines = || stdout.lines().chain(stderr.lines()).map(str::trim);
    let backend = lines().find_map(|l| l.strip_prefix("Using backend:")).map(str::trim);
    tracing::info!("BSRoformer {}: backend {}", cli.display(), backend.unwrap_or("unknown"));
    if backend == Some("CPU") && !is_cpu_build(cli) {
        let why: Vec<&str> = lines().filter(|l| l.starts_with("ggml_cuda_init") || l.starts_with("ggml_vulkan")).collect();
        return Err(SepError::FellBackToCpu(if why.is_empty() { "Using backend: CPU".to_string() } else { why.join(" | ") }));
    }
    Ok(())
}

/// The CLI is the processor build (`tools/bsroformer-cpu`); every other build is for a graphics card.
fn is_cpu_build(cli: &Path) -> bool {
    cli.parent().and_then(|d| d.file_name()).is_some_and(|n| n == "bsroformer-cpu")
}

#[cfg(test)]
mod device_tests {
    use super::*;
    use std::ffi::OsStr;

    const A: &str = "GPU-01234567-89ab-cdef-0123-456789abcdef";
    const B: &str = "GPU-fedcba98-7654-3210-fedc-ba9876543210";
    const VK: ChildTarget<'static> = ChildTarget::Vulkan { physical_index: 4 };

    fn visibility() -> Visibility {
        Visibility { cuda: Some(format!("{B},{A}").into()), vulkan: Some("7,4".into()) }
    }

    fn success(log: &str) -> Output {
        Output { status: Default::default(), stdout: vec![], stderr: log.as_bytes().to_vec() }
    }

    fn inspect(build: &str, target: ChildTarget<'_>, log: &str, check: impl Fn(&Command)) -> Result<(), SepError> {
        let cli = engine_cli_of(Path::new("root"), build);
        let engine = Separation::new(&cli, Path::new("model.gguf"), target, visibility())?;
        run_cli(&engine, Path::new("input.wav"), Path::new("output.wav"), &mut |cmd| {
            assert_eq!(cmd.get_args().count(), 3);
            assert_eq!(cmd.get_current_dir(), Path::new(cmd.get_program()).parent());
            assert!(!cmd.get_envs().any(|(key, _)| key == "PATH"));
            check(cmd);
            Ok(success(log))
        })
    }

    fn mask<'a>(cmd: &'a Command, key: &str) -> Option<&'a OsStr> {
        cmd.get_envs().find(|(k, _)| *k == key).map(|(_, value)| value.unwrap())
    }

    #[test]
    fn parallel_cuda_commands_are_isolated_and_do_not_change_the_parent() {
        let parent = || ["CUDA_VISIBLE_DEVICES", "GGML_VK_VISIBLE_DEVICES", "PATH"].map(std::env::var_os);
        let before = parent();
        std::thread::scope(|scope| {
            for uuid in [A, B] {
                scope.spawn(move || {
                    inspect("cuda12", ChildTarget::Cuda { uuid }, "Using backend: CUDA0", |cmd| {
                        assert_eq!(mask(cmd, "CUDA_VISIBLE_DEVICES"), Some(OsStr::new(uuid)));
                        assert_eq!(mask(cmd, "GGML_VK_VISIBLE_DEVICES"), None);
                    }).unwrap();
                });
            }
        });
        assert_eq!(parent(), before);
    }

    #[test]
    fn only_compatible_builds_run_and_cpu_or_inherit_leave_masks_alone() {
        for (build, target) in [
            ("cpu", VK),
            ("vulkan", ChildTarget::Cpu),
            ("cuda12", VK),
            ("vulkan", ChildTarget::Cuda { uuid: B }),
        ] {
            assert!(matches!(inspect(build, target, "", |_| panic!("unexpected spawn")), Err(SepError::Spawn(_))));
        }
        for (build, target) in [("cpu", ChildTarget::Cpu), ("cuda12", ChildTarget::Inherit)] {
            inspect(build, target, if build == "cpu" { "Using backend: CPU" } else { "" }, |cmd| {
                assert_eq!(mask(cmd, "CUDA_VISIBLE_DEVICES"), None);
                assert_eq!(mask(cmd, "GGML_VK_VISIBLE_DEVICES"), None);
            }).unwrap();
        }
    }

    #[test]
    fn invalid_and_excluding_masks_do_not_widen_visibility_or_poison_a_retry() {
        let cli = engine_cli_of(Path::new("root"), "vulkan");
        for mask in ["7,1", "7,,4", "-1,4", "", "4,4", "0,1"] {
            let masks = Visibility { cuda: None, vulkan: Some(mask.into()) };
            assert!(Separation::new(&cli, Path::new("model.gguf"), VK, masks).is_err(), "{mask}");
        }
        inspect("vulkan", VK, "Using backend: Vulkan0", |cmd| {
            assert_eq!(mask(cmd, "GGML_VK_VISIBLE_DEVICES"), Some(OsStr::new("4")));
        }).unwrap();
    }

    #[test]
    fn successful_exit_on_cpu_is_an_error_for_gpu_builds() {
        let log = "ggml_cuda_init: failed\nUsing backend: CPU";
        for target in [ChildTarget::Cuda { uuid: B }, ChildTarget::Inherit] {
            let err = inspect("cuda12", target, log, |_| {}).unwrap_err();
            assert!(matches!(err, SepError::FellBackToCpu(why) if why.contains("ggml_cuda_init: failed")));
        }
        assert!(matches!(inspect("vulkan", VK, "Using backend: CPU", |_| {}), Err(SepError::FellBackToCpu(_))));
    }

    #[test]
    fn whole_file_and_every_window_use_the_same_physical_device() {
        let dir = std::env::temp_dir().join(format!("dub-sep-target-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let cli = engine_cli_of(&dir, "vulkan");
        let model = dir.join("model.gguf");
        let engine = Separation::new(&cli, &model, VK, visibility()).unwrap();
        let mix = dir.join("mix.wav");
        for (frames, expected) in [(10, 1), (2500, 3)] {
            let out = dir.join(frames.to_string());
            std::fs::create_dir(&out).unwrap();
            wav::write_f32(&mix, &wav::Audio { sample_rate: 1, channels: 1, data: vec![0.25; frames] }).unwrap();
            let mut calls = 0;
            let stems = separate_into(&mix, &out, &engine, &mut |cmd| {
                calls += 1;
                assert_eq!(mask(cmd, "GGML_VK_VISIBLE_DEVICES"), Some(OsStr::new("4")));
                assert_eq!(mask(cmd, "CUDA_VISIBLE_DEVICES"), None);
                let args: Vec<_> = cmd.get_args().collect();
                std::fs::copy(args[1], args[2])?;
                Ok(success("Using backend: Vulkan0"))
            }).unwrap();
            assert_eq!(calls, expected);
            assert_eq!(wav::read_f32(&stems.vocals).unwrap().data.len(), frames);
            assert!(stems.instrumental.is_file());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_build_has_its_folder_and_the_processor_build_stays_where_it_was() {
        let root = Path::new("r");
        let dir = |b: &str| engine_cli_of(root, b).parent().unwrap().to_path_buf();
        assert_eq!(dir("cpu"), engine_dir_cpu(root));
        assert_eq!(dir("cuda12"), root.join("tools").join("bsroformer-cuda12"));
        assert_eq!(dir("vulkan"), root.join("tools").join("bsroformer-vulkan"));
        assert!(is_cpu_build(&engine_cli_of(root, "cpu")) && !is_cpu_build(&engine_cli_of(root, "vulkan")));
    }

    #[test]
    fn the_error_line_leads_the_tail() {
        let t = engine_tail("loading\nError: gguf_init_from_file: failed to open GGUF file\n", "ggml_cuda_init: found 1 CUDA devices\n");
        assert!(t.starts_with("Error: gguf_init_from_file"), "{t}");
        assert!(t.contains("loading") && t.contains("ggml_cuda_init"));
        assert_eq!(engine_tail("a\n", "b\n"), "a | b");
    }

    #[cfg(windows)]
    #[test]
    fn a_cyrillic_path_reaches_the_engine_as_its_short_name() {
        let dir = std::env::temp_dir().join(format!("dub-sep-путь-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("модель.gguf");
        std::fs::write(&model, b"x").unwrap();
        let ascii = std::env::temp_dir().join("plain.wav");
        assert_eq!(engine_path(&ascii).unwrap(), ascii);
        match engine_path(&model) {
            Ok(short) => {
                assert!(short.to_str().unwrap().is_ascii(), "{}", short.display());
                assert_eq!(std::fs::read(&short).unwrap(), b"x", "the short name opens the same file");
                let out = engine_path(&dir.join("vocals.wav")).unwrap();
                assert!(out.to_str().unwrap().is_ascii() && out.ends_with("vocals.wav"));
            }
            Err(e) => assert!(e.to_string().contains("8.3"), "{e}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
