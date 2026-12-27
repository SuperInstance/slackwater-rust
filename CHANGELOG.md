# Changelog

All notable changes to **slackwater-rust** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Publish readiness (2026-12-26): `flux-core`/`lattice-core` package
  names were taken on crates.io by other projects; renamed to
  `slackwater-flux-core` / `slackwater-lattice-core` (lib target names
  unchanged). `harmony-core` bumped to 0.1.1 (0.1.0 published
  2026-08-03). `tensor-midi-core` path dependencies now carry versions.
  Per-crate README/LICENSE and keywords/categories completed.
- Thor proving-ground experiment
  (`crates/integration-tests/examples/thor_proving_ground.rs`) and
  measured results in `docs/THOR-PROVING-GROUND.md`.

### harmony-core 0.2.0
- A steady rhythm with small jitter now scores as flow; before, it scored far above the threshold.
- One interval, negative, NaN or infinite input is full friction, not flow.
- The detector counts consecutive low readings, as its documentation said.
- `FlowStateProtector::active_actions` lists every action the current level calls for.

## [0.1.0] — 2026-08-03

### Added
- Rust workspace: 7 crate slots across a 12-layer architecture
- **flux-core** (Layer 1): exact arithmetic, 8-bit error mask, SWMIDI event packing
- **lattice-core** (Layer 4): Eisenstein A₂ lattice math for build placement
  - Region system, snapping, collision detection, neighbor queries
- **harmony-core** (Layer 6): Φ computation, Hurst exponent, flow state detection
  - Entropy analysis, cadence tracking, protector logic
- 228 tests — all passing, zero `unsafe`
- Benches for packing (flux-core), snapping (lattice-core), Hurst (harmony-core)
- Engineering-manual READMEs for workspace + all three implemented crates
- crates.io metadata: description, license, repository, keywords
- 4 stub crates: swmidi (Layer 2), tempo-core (Layer 3), tminus-core (Layer 5),
  perception-core (Layer 7)
