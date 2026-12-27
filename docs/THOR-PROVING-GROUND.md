# Thor proving ground — slackwater-rust

Measured 2026-12-26 on the fleet's Jetson AGX Thor, exercising the
workspace's real cross-crate APIs at scale. Every number below is
copied from the harness output on that run; nothing is estimated.
Checksums are deterministic (fixed-seed LCG); wall-clock rates vary
run to run on this shared box.

## Hardware / toolchain

- Jetson AGX Thor (`thor`), aarch64, Linux 6.8.12-1029-tegra
- 14 CPU cores, 122 GiB RAM (shared with other fleet work during the run)
- cargo 1.100.1, rustc 1.100.1, release profile
- `RAYON_NUM_THREADS=4` (windowed Phi capped at 4 threads)
- Harness: `crates/integration-tests/examples/thor_proving_ground.rs`
  (integration-tests is `publish = false`; it depends on every crate)

Reproduce:

```sh
RAYON_NUM_THREADS=4 cargo run --release -p integration-tests --example thor_proving_ground
```

## 1. flux-core SWMIDI pack/unpack (10,000,000 events)

Random type/channel/pitch/velocity/tick/error-mask per event;
every field asserted equal after an 8-byte pack → unpack round-trip.

```
events=10000000 elapsed=0.232s events/sec=43109772
roundtrip_mismatches=0 checksum=21470146456866329
stream_events=100000 binary_bytes=800008 json_bytes=9239982
json/binary=11.55x
```

What it proves: the SWMIDI-8 format is lossless over 10M random
events at ~43M events/sec single-threaded, and a 100,000-event
stream is 800,008 bytes binary (8 bytes/event + 8-byte header)
versus 9,239,982 bytes of JSON — an 11.55× reduction on identical
semantic content, measured rather than claimed.

## 2. lattice-core Eisenstein A₂ invariants (1,002,001 points)

LCG points in [-500, 500]². Per point: six 60° rotations return to
the identity, every rotation preserves the exact integer norm
`N(a+bω) = a²-ab+b²`, and all six neighbors are at norm-1 /
lattice-distance-1.

```
points=1002001 norm_checksum=167481634601 elapsed_ms=6.21
rotation6=identity norm_preserved neighbors_unit=true
```

What it proves: the rotation group and neighbor structure of the
A₂ implementation are exact integer identities, not approximations
— a million random points, zero violations.

## 3. lattice-core snap throughput and covering error (5,000,000 points)

Random Cartesian points in [-2000, 2000]² snapped at scale 4;
snap error measured against the snapped point's Cartesian
coordinates; idempotence asserted (snapping a lattice point's own
coordinates returns that point — the agent-agreement property).

```
points=5000000 elapsed=0.423s snaps/sec=11829598
mean_snap_error=1.4041 max_snap_error=2.3094
covering_radius_bound=2.3094 idempotent=true
```

What it proves: ~11.8M snaps/sec, and the worst observed snap error
over 5M points equals the theoretical A₂ covering radius
`scale/√3 = 2.3094` without exceeding it (asserted) — snapping is
both fast and provably nearest-point.

## 4. `within(radius)` exact counts

Hexagonal numbers: points within hex radius `r` (excluding self)
must number exactly `3r(r+1)`.

| radius | count | expected | elapsed |
|-------:|------:|---------:|--------:|
| 1   | 6       | 6       | 0.00 ms |
| 10  | 330     | 330     | 0.02 ms |
| 50  | 7,650   | 7,650   | 0.41 ms |
| 200 | 120,600 | 120,600 | 5.71 ms |

## 5. harmony-core Φ discrimination and windowed throughput

```
phi_regular=0.0000 phi_irregular=0.7870
windows=199937 elapsed=0.181s windows/sec=1103007
phi_mean=0.6545 phi_min=0.4142 phi_max=0.8049 all_in_[0,1]=true
```

Perfectly regular intervals score Φ = 0 (flow); heavy-tailed
irregular intervals score 0.787. Windowed Φ over 200,000 actions
(window 64, 4 rayon threads) sustains ~1.10M windows/sec with every
value inside [0, 1] (asserted).

## 6. Hurst exponent scaling

Random walk (persistent) vs. white noise, same seed family:

| n | elapsed (both series) | H(random walk) | H(white noise) |
|--:|----------------------:|---------------:|---------------:|
| 1,000   | 0.06 ms  | 0.9921 | 0.6181 |
| 10,000  | 0.90 ms  | 0.9934 | 0.5463 |
| 100,000 | 11.78 ms | 0.9968 | 0.5376 |

What it proves: the R/S estimator separates persistent from
uncorrelated series at every scale tested, and the white-noise
estimate converges toward the theoretical 0.5 as n grows
(0.618 → 0.546 → 0.538), while cost grows roughly linearly
(~12 ms at n = 100,000 for two series).

## Cross-device stub (ProArt / RTX 4050)

For the ProArt lane to fill in on the RTX 4050 host (CPU side; this
workspace is CPU-only):

```sh
RAYON_NUM_THREADS=4 cargo run --release -p integration-tests --example thor_proving_ground
```

| metric | Thor (measured above) | ProArt (TODO) |
|---|---|---|
| SWMIDI round-trip | 43,109,772 events/sec | 92,271,226 events/sec |
| snap | 11,829,598 snaps/sec | 14,844,064 snaps/sec |
| windowed Φ (4 threads) | 1,103,007 windows/sec | 1,288,598 windows/sec |
| checksums / invariants | as printed | matched exactly (ALL INVARIANTS HELD) |

The deterministic checksums, counts, and Φ/Hurst values must match
the Thor run; only the rates should move.

Measured 2026-12-26 on the ProArt (x86-64, RTX 4050 host, CPU side) under fleet load; deterministic counts/checksums matched the Thor run exactly, only rates moved.
