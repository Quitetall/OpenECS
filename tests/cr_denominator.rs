//! The compression-ratio denominator is the true source sample bytes.
//!
//! Metric version 1 divided by the length of the 8-byte-per-sample `i64`
//! reference container, which overstated every CR on 16-bit data by about 4x.
//! These tests pin the version-2 definition: `CR = n_samples * bytes_per_sample
//! / compressed_bytes` with 2 bytes for EDF and 3 for BDF, and that results of
//! different metric versions are never compared.

use open_eeg_codec_standard::adapter::Codec;
use open_eeg_codec_standard::edf::read_edf;
use open_eeg_codec_standard::harness::{
    self, run_measured_with, BDF_SAMPLE_BYTES, EDF_SAMPLE_BYTES,
};
use open_eeg_codec_standard::report::{
    check_comparable, leaderboard, CodecIdentity, CorpusIdentity, EcsReport, EcsSubmission,
};
use open_eeg_codec_standard::subprocess::write_edf_bytes;
use open_eeg_codec_standard::{LEGACY_METRIC_VERSION, METRIC_VERSION};

/// A lossless codec whose blob size is fixed, so the exact CR is known.
struct FixedBlob {
    original: Vec<Vec<i64>>,
    blob_len: usize,
}

impl Codec for FixedBlob {
    fn name(&self) -> &str {
        "fixed-blob"
    }
    fn declared_lossless(&self) -> bool {
        true
    }
    fn encode(&self, _signal: &[Vec<i64>], _fs: f64) -> Vec<u8> {
        vec![0u8; self.blob_len]
    }
    fn decode(&self, _blob: &[u8]) -> Vec<Vec<i64>> {
        self.original.clone()
    }
}

fn signal() -> Vec<Vec<i64>> {
    (0..3)
        .map(|c| {
            (0..1000)
                .map(|i| (((i * 31 + c * 7) % 400) as i64) - 200)
                .collect()
        })
        .collect()
}

const N_SAMPLES: u64 = 3 * 1000;
const BLOB_LEN: usize = 1500;

#[test]
fn edf_fixture_cr_is_two_bytes_per_sample() {
    // A real EDF file through the real reader, not a hand-built signal.
    let sig = signal();
    let bytes = write_edf_bytes(&sig, 250.0).expect("int16 signal writes as EDF");
    let path = std::env::temp_dir().join(format!("openecs_cr_{}.edf", std::process::id()));
    std::fs::write(&path, &bytes).expect("write edf");
    let edf = read_edf(&path).expect("read edf");
    let _ = std::fs::remove_file(&path);
    assert_eq!(edf.channels, sig);

    let codec = FixedBlob {
        original: edf.channels.clone(),
        blob_len: BLOB_LEN,
    };
    let rep = harness::run(&codec, &edf.channels, edf.fs);
    assert!(rep.bit_exact);
    assert_eq!(rep.cr, (N_SAMPLES * 2) as f64 / BLOB_LEN as f64);
    assert_eq!(rep.cr, 4.0);
    assert_eq!(rep.metric_version, METRIC_VERSION);
}

#[test]
fn bdf_fixture_cr_is_three_bytes_per_sample() {
    let sig = signal();
    let codec = FixedBlob {
        original: sig.clone(),
        blob_len: BLOB_LEN,
    };
    let rep = run_measured_with(&codec, &sig, 250.0, 1, BDF_SAMPLE_BYTES);
    assert_eq!(rep.cr, (N_SAMPLES * 3) as f64 / BLOB_LEN as f64);
    assert_eq!(rep.cr, 6.0);
}

#[test]
fn explicit_width_matches_default_for_edf() {
    let sig = signal();
    let codec = FixedBlob {
        original: sig.clone(),
        blob_len: BLOB_LEN,
    };
    let a = harness::run(&codec, &sig, 250.0);
    let b = run_measured_with(&codec, &sig, 250.0, 1, EDF_SAMPLE_BYTES);
    assert_eq!(a.cr, b.cr);
    assert_eq!(a.peak_bytes, b.peak_bytes);
}

#[test]
fn corpus_pooled_cr_uses_source_bytes() {
    let sig = signal();
    let codec = FixedBlob {
        original: sig.clone(),
        blob_len: BLOB_LEN,
    };
    let (_, summary) = harness::run_corpus(&codec, &[(sig.clone(), 250.0), (sig, 250.0)]);
    assert_eq!(summary.mean_cr, 4.0);
}

fn report_with(version: u32) -> EcsReport {
    let sig = signal();
    let codec = FixedBlob {
        original: sig.clone(),
        blob_len: BLOB_LEN,
    };
    let mut r = harness::run(&codec, &sig, 250.0);
    r.metric_version = version;
    r
}

#[test]
fn report_without_metric_version_reads_as_legacy() {
    let mut v: serde_json::Value = serde_json::from_str(&report_with(2).to_json()).unwrap();
    v.as_object_mut().unwrap().remove("metric_version");
    let old = EcsReport::from_json(&v.to_string()).expect("a 1.1-era report still parses");
    assert_eq!(old.metric_version, LEGACY_METRIC_VERSION);
}

#[test]
fn mixed_metric_versions_are_refused() {
    let new = report_with(METRIC_VERSION);
    let old = report_with(LEGACY_METRIC_VERSION);
    assert!(check_comparable(&[new.clone(), new.clone()]).is_ok());
    let err = check_comparable(&[new.clone(), old.clone()]).unwrap_err();
    assert_eq!(err.versions, vec![1, METRIC_VERSION]);
    // v2 (old N, no band floors) against the current version is refused too.
    let v2 = report_with(2);
    assert_eq!(
        check_comparable(&[report_with(METRIC_VERSION), v2])
            .unwrap_err()
            .versions,
        vec![2, METRIC_VERSION]
    );
    let board = leaderboard(&[new, old]);
    assert!(board.contains("REFUSED"), "{board}");
    assert!(
        !board.contains("fixed-blob"),
        "no ranking is printed: {board}"
    );
}

#[test]
fn submissions_of_different_versions_are_not_comparable() {
    let mk = |version: u32| {
        let r = report_with(version);
        let summary = harness::summarize("fixed-blob", &[(r.clone(), 6000, 1500)]);
        let mut s = EcsSubmission::new(
            CodecIdentity {
                name: "fixed-blob".into(),
                manifest_sha256: None,
            },
            CorpusIdentity {
                name: "c".into(),
                version: "1".into(),
            },
            vec![r],
            summary,
        );
        s.metric_version = version;
        s
    };
    assert!(mk(3).ensure_comparable(&mk(3)).is_ok());
    assert!(mk(3).ensure_comparable(&mk(1)).is_err());
    assert!(mk(3).ensure_comparable(&mk(2)).is_err());
}
