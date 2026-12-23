# OpenECS specification changelog

All notable changes to the OpenECS standard. The spec was versioned
independently of the `open-eeg-codec-standard` crate through 0.9.x; from 1.1 the
crate carries the spec's version line. See [`OpenECS-v1.1.md`](OpenECS-v1.1.md)
§11 for the version/stability policy.

## 2.0 — 2026-12-23 (crate 2.0.0)

**Tier N (Near-Lossless) now carries tier C's per-band floors. A major revision
under §11 (a tier threshold changed); grades are not comparable across it.**

- **The defect.** v1.x gave N no per-band floors, on the claim that a PRD of at most
  5 % overall is already inside every clinical band floor. It is not. Global PRD is
  energy-weighted: gamma holds about 1 % of the energy, so a 50 % gamma PRD adds only
  0.5² × 0.01 = 0.25 % error energy, which is exactly 5 % global PRD. A codec could
  grade N while failing C's per-band floors, a tier inversion.
- **The fix.** N passes only if its global gate (R ≥ 0.99, PRD ≤ 5 %, CR ≥ 1.0) and
  C's per-band floors (delta 0.5–4 Hz PRD ≤ 5 / R ≥ 0.98, theta ≤ 7 / 0.97, alpha
  ≤ 8 / 0.96, beta ≤ 12 / 0.93, gamma 30–50 Hz ≤ 20 / 0.85) all pass. A failing band
  appears in `violations` as for C ("gamma PRD 50.00% > 20.00%"). Bands that are not
  measured are still not penalized (§2.2). Both tiers are built from one function in
  `src/levels.rs`, so they cannot drift apart.
- **Why 2.0 and not 1.3.** §11 reserves the major version for "any change to a tier
  threshold"; adding floors to N is one. A v1.x grader would also accept a v2.0 report
  as an additive minor, and so mix grades from two tier tables. `SPEC_MAJOR` is now 2,
  so a v1 grader refuses a 2.0 submission. v1.2 stays frozen beside it.
- **Comparability.** `metric_version` is now 3 (§9.1: it names the definitions the
  numbers and grades were computed under). Reports of version 3 and of 1 or 2 are
  refused by `check_comparable` and `ensure_comparable`. Any v1.x N grade must be
  regraded: a codec that graded N may now grade C, M or A, or below floor.
- **Files.** `SPEC/OpenECS-v2.0.md` is the new normative text; `SPEC/levels.json`
  regenerated; `tests/golden/submission_v1.json` regenerated for the new versions;
  `tests/spec_thresholds.rs` pins N's bands; new regression tests in `src/levels.rs`
  and `tests/ecs_gate.rs`. `SPEC_VERSION` is `"2.0"`, `METRIC_VERSION` 3.
- **Not changed:** the schema file names (`ecs-*-v1.json`) and every other threshold.

## 1.2 — 2026-12-14 (crate 1.2.0)

**Fixes the compression-ratio denominator. No tier threshold changed.**

- **CR was about 4x too high on EDF data.** v1.0/v1.1 divided by the size of the
  signal under the `i64` reference container, 8 bytes per sample. EDF samples are
  `int16` (2 bytes), BDF `int24` (3 bytes). CR is now
  `n_samples × bytes_per_sample / compressed_bytes` with the true source width
  (§3.3). Throughput (MiB/s) and `peak_bytes` use the same denominator. Every
  v1.0/v1.1 CR, and every number derived from it (QS, the corpus pooled CR), must be
  divided by `8 / bytes_per_sample` (4 for EDF) to be comparable; or, better,
  regraded.
- **`metric_version`.** Reports and submissions carry `metric_version` (1 = old,
  2 = this release); a document without it is read as 1. `report::check_comparable`
  and `EcsSubmission::ensure_comparable` refuse mixed versions, and `leaderboard`
  prints a refusal instead of a ranking when given mixed versions. The JSON schemas
  gain the optional field.
- **Consequence for the reference `store` codec.** Its blob is the `i64` container, so
  against `int16` source it is CR ≈ 0.25 and falls below the L floor (0.8): it no
  longer grades L. Tests and goldens that used `store` as the L exemplar use `gzip`.
  The demo `quantize` codec now gzips its quantized container (it previously reached
  the N tier only because its uncompressed blob scored CR ≈ 1.0 on the old basis).
- **`indicatif` 0.17 → 0.18 and `console` 0.15 → 0.16.** 0.17 depends on the
  unmaintained `number_prefix` (RUSTSEC-2025-0119). Used only by the `openecs` CLI
  progress bar; neither appears in a public signature. (This was prepared as an
  unpublished 1.1.1 and folded into 1.2.0.)
- **Not changed, to be decided by the owner:** the tier CR floors (20 / 100 / 200 for
  C / M / A) were set against the old basis; they are untouched here.
- **API (crate 1.2.0).** Added: `METRIC_VERSION`, `LEGACY_METRIC_VERSION`,
  `harness::{source_bytes, run_measured_with, EDF_SAMPLE_BYTES, BDF_SAMPLE_BYTES}`,
  `report::{check_comparable, MetricVersionMismatch}`,
  `EcsSubmission::ensure_comparable`, and a `metric_version` field on `EcsReport`
  and `EcsSubmission` (struct literals need it). `SPEC_VERSION` is `"1.2"`.
  `SPEC/OpenECS-v1.2.md` is the new normative text; v1.1 stays frozen.

## 1.1 — 2026-09-05 (crate 1.1.0)

**No threshold changed.** The tier table is byte-for-byte what 1.0 published;
`tests/spec_thresholds.rs` pins it independently and still passes. A minor
revision under §11.

- **Corpus content identity (§8.2).** A manifest now carries
  `[content_identity] version = 1, digest = <sha256 hex>`: SHA-256 over the corpus
  name/version, the byte-wise-sorted relative paths, each file's exact shape and
  exact rational sample rate (`fs_num`/`fs_den`, §8.2.3), and every decoded `i64`
  sample (per-file `payload_digest`, §8.2.1). No floating-point value is hashed. The
  construction is specified byte-exactly; `tools/content_identity_kat.py` is an
  independent standard-library Python implementation whose known-answer vectors —
  the full pre-hash byte strings, hex-dumped — are frozen in
  `tests/golden/content_identity_kat.json` and re-derived by
  `tests/content_identity_kat.rs`.
- **The ABIR dependency is gone.** 0.9.x computed the corpus identity by projecting
  the corpus into the ABIR data model, pulled from a git revision. The standard is
  vendor-neutral and codec-agnostic; its identity must not depend on one vendor's
  data model, and a public crate must not depend on a git pin. `Cargo.toml` has no
  git dependency; `cargo check --locked` succeeds from a clean clone.
- **Legacy `[abir_identity]` (§8.3).** Read, warned about on stderr by the CLI,
  never verified, never written, never an error — every 0.9.x corpus still grades.
  `corpora/ecs-smoke.toml` ships both blocks for this one release.
- **Smoke corpus identity.** `ecs-smoke` 1.0.0 →
  `93061ae3ef0e74887c90b978f63fc82e46e4e1e17ae249bc826d1d5e60e45e7d`, frozen in
  `tests/corpus_integrity.rs`.
- **`spec_version` is now `"1.1"`** on every report, submission and emitted
  manifest; `openecs emit-corpus-manifest` writes `fs_num`/`fs_den` and the
  content identity. The manifest schema gains the new fields (additive).
- **API (crate 1.1.0, breaking vs 0.9.2).** Removed: `abir` re-exports,
  `CorpusAbirIdentity`, `ABIR_IDENTITY_SCHEMA`, `decoded_signal_content_id`,
  `semantic_content_id`, `semantic_content_id_from_payloads`. Added:
  `ContentIdentity`, `LegacyAbirIdentity`, `payload_digest`, `payload_preimage`,
  `content_digest`, `content_preimage`, `exact_rational`, `hex_lower`,
  `CorpusManifest::{content_identity_of, legacy_warnings}`,
  `CorpusFileEntry::{fs_num, fs_den, sample_rate_rational}`. The projection the
  0.9.x code computed lives on, verbatim, in the LamQuant `eagle` crate
  (`openecs_corpus_abir_content_id`) for anyone who needs the old value.

### Also in 1.1 (accumulated as "Unreleased" after 1.0)

- **Added `SPEC/levels.json`** — a machine-readable export of the tier ladder,
  generated by `openecs levels` and drift-checked against `levels::levels()` by
  `tests/spec_thresholds.rs::committed_levels_json_matches_the_table`. It exists
  because implementers in other languages, and any charting or dashboard code,
  otherwise re-type the floors; a re-typed floor keeps grading against the spec
  revision it was copied from. Pin against this file, not against a transcription.
  Carries `"schema": "openecs.levels/v1"` so a consumer can assert the shape it
  parsed, and `crate_version` so it can record what it graded against.
- **Added `openecs levels`** — prints that JSON on stdout.
- **Added `tools/ecs_admissible.py`** — plots measured `(CR, R)` results against
  the admissible region of each tier and emits a parsable package
  (`verdict.json` with signed per-criterion gaps, `chart.svg`, `summary.txt`,
  `MANIFEST.json` with SHA-256s). Answers "how far from the next tier, and which
  criterion is blocking", which the pass/fail grade alone does not.

## 1.0 — 2026-06-19 (first OpenECS release)

The Open EEG Codec Standard: a vendor-neutral, codec-agnostic benchmark for EEG
compression. (Lineage: extracted and rebranded from an in-house quality
standard; OpenECS v1.0 is the first independent, public release.)

### The standard
- **Five tiers**, strictness order **L < N < C < M < A**:
  - `ECS-L` Lossless — bit-exact (integer-domain PRD = 0), CR ≥ 0.8.
  - `ECS-N` Near-Lossless — R ≥ 0.99, PRD ≤ 5 %, CR ≥ 1.0, no per-band reqs
    (the strongest non-lossless tier; for small-error, not-bit-exact codecs).
  - `ECS-C` Clinical — R ≥ 0.95, PRD ≤ 9 %, CR ≥ 20 + per-band δθαβγ floors.
  - `ECS-M` Monitoring — R ≥ 0.85, PRD ≤ 20 %, CR ≥ 100 + per-band.
  - `ECS-A` Alerting — R ≥ 0.70, PRD ≤ 40 %, CR ≥ 200 + per-band.
- **Codec-conformance contract** (§6): a file-based CLI
  (`encode <in> <out>` / `decode <in> <out> --channels --samples --rate --dtype`)
  that makes ANY codec, in ANY language, gradable with no source integration.
- **Codec manifest** (§7) + **corpus manifest** (§8) schemas (JSON Schema
  mirrors under `schemas/`), and a **results-submission envelope** (§9,
  `EcsSubmission` wrapping per-file `EcsReport`s).
- **Verify-don't-trust** lossless gate (integer-domain exact equality).
- **Optional task-concordance axis** (§10) — codec-agnostic downstream-task
  preservation, reported separately and **out of the tier gates**.
- **Version/stability policy** (§11): SemVer-style; a threshold/metric/L-gate
  change is a major bump. A grader accepts manifests of its major or older.

### Reference tooling (`openecs` CLI)
- `openecs bench` — grade the codec under test + built-in baselines, ranked,
  with a **95 % bootstrap CI** on mean R and a **paired sign-test** p-value vs
  the strongest baseline.
- Parallel, bounded-memory corpus grading (`rayon`) with a live progress bar;
  **median throughput** (citable). Colored unicode-boxed read-out + grade
  badges + sparklines; ASCII charts (`--charts`); a self-contained **HTML
  report** (`--report`, inline SVG, no JS). Real `--help` (clap).
- **ECS-Bench-v1** — the canonical, hash-pinned, publicly-downloadable corpus
  (PhysioNet CHB-MIT subset) under `bench/ECS-Bench-v1/`; an offline synthetic
  smoke corpus (`corpora/ecs-smoke.toml`) is the zero-download default.

### Notes
- Canonical thresholds live in `src/levels.rs` and are pinned by
  `tests/spec_thresholds.rs`. Confidence intervals + significance are derived at
  render time (not stored in the submission). `throughput_mibs` is rounded to
  0.001 MiB/s (stable + JSON-round-trip safe).
