use super::*;
use crate::tcpp::{engine_dir, helper_path, Build, DeviceKey, Target, VAD};

fn cpu() -> Target {
    Target {
        build: Build::Cpu, expected_sha: "c".repeat(40),
        device: DeviceKey { kind: "cpu".into(), uuid: None, id: None },
    }
}

#[test]
fn explicit_cpu_passes_silero_audio_and_preserves_frame_intervals() {
    let root = Path::new("fixture");
    let target = cpu();
    let pcm = vec![0.25; FRAME * 10];
    let probs = target.helper(root, &VAD, &pcm, |dir, build, sha| {
        assert_eq!(dir, engine_dir(root, Build::Cpu));
        assert_eq!(build, Build::Cpu);
        assert_eq!(sha, target.expected_sha);
        Ok(dub_tcpp::ReleaseProbe {
            build, version: "fixture".into(), source_sha: sha.into(), commit: sha[..12].into(),
            metadata_only: false, device: false, turn: false, diar: false,
        })
    }, |dir, path, samples| {
        assert_eq!(dir, engine_dir(root, Build::Cpu));
        assert_eq!(path, helper_path(root, &VAD));
        assert_eq!(samples, pcm);
        Ok(vec![0.9; samples.len() / FRAME])
    }).unwrap();
    assert_eq!(speech(&probs, pcm.len(), &VadConfig::default()), [(0., 0.32)]);
}

#[test]
fn unsupported_targets_and_strict_abi_never_run_stable_vad() {
    let root = Path::new("fixture");
    for device in [
        DeviceKey { kind: "cuda".into(), uuid: Some("one".into()), id: None },
        DeviceKey { kind: "cpu".into(), uuid: None, id: Some("one".into()) },
    ] {
        let target = Target { device, ..cpu() };
        let error = probabilities_selected(root, &target, &[0.; FRAME]).unwrap_err();
        assert!(error.contains("silero-vad") && error.contains("CPU helper"));
    }
    let result: Result<(), _> = cpu().helper(root, &VAD, &[0.; FRAME], |_, build, sha| {
        Ok(dub_tcpp::ReleaseProbe {
            build, version: "strict".into(), source_sha: sha.into(), commit: sha[..12].into(),
            metadata_only: true, device: true, turn: true, diar: true,
        })
    }, |_, _, _| panic!("unexpected VAD load"));
    assert!(result.unwrap_err().contains("no selected helper API"));
}
