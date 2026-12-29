use super::*;
use super::tests::{wav, Told};
use std::sync::{Arc, Mutex};

fn card(uuid: &str) -> Target {
    Target {
        build: Build::Cuda,
        expected_sha: "a".repeat(40),
        device: DeviceKey { kind: "cuda".into(), uuid: Some(uuid.into()), id: Some("shared".into()) },
    }
}

#[test]
fn two_jobs_keep_their_keys_when_cards_reorder() {
    let root = Path::new("fixture");
    let model = model("parakeet-v3").unwrap();
    let first = TcppEngine::new_selected(root, card("one"), model);
    let second = TcppEngine::new_selected(root, card("two"), model);
    let mut cards = [card("one").device, card("two").device];
    for expected in [[0, 1], [1, 0]] {
        for (engine, index) in [&first, &second].into_iter().zip(expected) {
            engine.target.as_ref().unwrap().open(&engine.engine_dir, &engine.model, |release, path, key| {
                assert_eq!(release.engine_dir, engine_dir(root, Build::Cuda));
                assert_eq!(release.build, Build::Cuda);
                assert_eq!(release.expected_sha, "a".repeat(40));
                assert_eq!(path, model_path(root, model));
                assert_eq!(key, Some(&cards[index]));
                Ok(())
            }).unwrap();
        }
        cards.reverse();
    }
}

#[test]
fn missing_uuid_and_ambiguous_id_errors_are_not_retried_as_auto() {
    let mut ambiguous = card("one");
    ambiguous.device.uuid = None;
    for (target, reason) in [(card("gone"), "device not found"), (ambiguous, "ambiguous device")] {
        let mut calls = 0;
        let result = target.open(Path::new("dir"), Path::new("model"), |_, _, key| {
            calls += 1;
            assert_eq!(key, Some(&target.device));
            Err::<(), _>(reason.to_string())
        });
        assert_eq!(result.unwrap_err(), reason);
        assert_eq!(calls, 1);
    }
}

#[test]
fn explicit_cpu_is_not_legacy_and_invalid_modes_never_load() {
    let root = Path::new("fixture");
    let model = model("nemotron").unwrap();
    let legacy = TcppEngine::new(root, Build::Cpu, model);
    assert!(legacy.target.is_none() && legacy.selected.is_none());
    assert!(legacy.with_vocabulary(vec!["word".into()]).is_err());
    let cpu = Target {
        build: Build::Cpu, expected_sha: "b".repeat(40),
        device: DeviceKey { kind: "cpu".into(), uuid: None, id: None },
    };
    cpu.open(root, Path::new("model"), |engine, _, key| {
        assert_eq!(engine.build, Build::Cpu);
        assert_eq!(key.unwrap().kind, "cpu");
        Ok(())
    }).unwrap();
    let mut engine = TcppEngine::new_selected(root, cpu, model);
    assert!(engine.words(&[0.; 512], "ru").unwrap_err().to_string().contains("unverified_release"));
    assert!(engine.stream(&Default::default()).err().unwrap().contains("unverified_release"));
    assert!(engine.selected.is_none());
    let engine = engine.with_vocabulary(vec!["word".into()]).unwrap();
    assert!(engine.stream(&Default::default()).err().unwrap().contains("offline"));
    let invalid = card("");
    let result: Result<(), _> = invalid.open(root, root, |_, _, _| panic!("unexpected load"));
    assert!(result.unwrap_err().contains("invalid ASR device"));
}

#[test]
fn multiple_batches_keep_language_vocabulary_times_and_abort_slots() {
    let opts = AsrOptions { language: Some("ru".into()), vocabulary: vec!["слово".into()], buffered: None };
    let mut sizes = Vec::new();
    let pcm = [0.; 1600];
    let results = batches(&[pcm.as_slice(); 19], &opts, |group, options| {
        sizes.push(group.len());
        assert_eq!(options.language.as_deref(), Some("ru"));
        assert_eq!(options.vocabulary, ["слово"]);
        Ok(group.iter().enumerate().map(|(i, piece)| {
            assert_eq!(piece.len(), 1600);
            if i == 1 {
                return Err("aborted".into());
            }
            Ok(Transcript {
                text: "слово".into(), detected_language: Some("ru".into()), timing: dub_tcpp::metadata::Timing::Word,
                words: vec![dub_tcpp::Word { word: "слово".into(), start: 0.01, end: 0.05 }],
            })
        }).collect())
    }).unwrap();
    assert_eq!(sizes, [16, 3]);
    assert_eq!(results.len(), 19);
    for (index, item) in results.into_iter().enumerate() {
        if matches!(index, 1 | 17) {
            assert_eq!(item.unwrap_err(), "aborted");
        } else {
            let words = ours(timed_words(item.unwrap()).unwrap());
            assert_eq!((words[0].start, words[0].end), (0.01, 0.05));
        }
    }
}

#[test]
fn auto_hears_once_and_explicit_language_and_short_audio_skip_helper() {
    let dir = std::env::temp_dir().join(format!("dub-asr-target-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let short = wav(&dir, 0.25);
    let long = wav(&dir, 1.0);
    let model = model("nemotron").unwrap();
    let told = Arc::new(Mutex::new(Vec::new()));
    let mut selected = with_heard_language_selected(Box::new(Told(told.clone())), &dir, card("one"), model);
    selected.transcribe(&long, "en").unwrap();
    selected.transcribe(&short, "auto").unwrap();
    assert!(selected.transcribe(&long, "auto").unwrap_err().to_string().contains("CPU helper"));
    let mut engine = wrap_language(Box::new(Told(told.clone())), model, move |pcm| {
        hear(model, pcm, |samples, allowed| {
            assert_eq!(samples.len(), 16000);
            assert_eq!(allowed, model.languages);
            Ok(LangGuess { ranked: vec![("ru".into(), 0.9)], allowed_mass: 1.0 })
        })
    });
    engine.transcribe(&long, "auto").unwrap();
    engine.transcribe_turns(&dir.join("not-read.wav"), &[], "").unwrap();
    assert_eq!(*told.lock().unwrap(), ["en", "auto", "ru", "ru"]);
    std::fs::remove_file(short).unwrap();
    std::fs::remove_file(long).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
