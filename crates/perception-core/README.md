# perception-core

Layer 7 of the Slackwater stack: multi-track MIDI encoding and convergence detection across agent tracks.

Part of the [slackwater-rust](https://github.com/SuperInstance/slackwater-rust)
workspace. Measured at scale on a Jetson AGX Thor — see
`docs/THOR-PROVING-GROUND.md` in the repository.

## License

MIT

## Install

```toml
[dependencies]
perception-core = "0.1"
```

## Example

```rust
use perception_core::{MultiTrack, Track, TrackEvent};

fn main() {
    let mut a = Track::new("agent-a", 0);
    a.add_event(TrackEvent::from_eisenstein(96, 2, -1));
    let mut b = Track::new("agent-b", 1);
    b.add_event(TrackEvent::from_eisenstein(96, 2, -1));
    let mut fleet = MultiTrack::new();
    fleet.add_track(a);
    fleet.add_track(b);
    let report = fleet.analyze(0);
    println!("convergences: {}", report.total_convergences());
}
```

Run it with `cargo run --example basic`. Full API: <https://docs.rs/perception-core>.

## Limitations

Convergence means same packed position at the same tick (within the chosen tolerance); near-misses in time or space are reported separately, not merged. Positions are packed into u32, so coordinates must fit the 16-bit halves.

## Slackwater stack

Part of the Slackwater Rust workspace; sibling crates: [slackwater-flux-core](https://crates.io/crates/slackwater-flux-core) · [swmidi](https://crates.io/crates/swmidi) · [tempo-core](https://crates.io/crates/tempo-core) · [slackwater-lattice-core](https://crates.io/crates/slackwater-lattice-core) · [tminus-core](https://crates.io/crates/tminus-core) · [harmony-core](https://crates.io/crates/harmony-core) · [perception-core](https://crates.io/crates/perception-core) · [tensor-midi-core](https://crates.io/crates/tensor-midi-core).
Handoffs: `swmidi` is the 8-byte wire format, `tempo-core` owns the
96-PPQ tick clock, `slackwater-flux-core` carries exact coordinates and
the error mask, and the remaining layers consume those shared types.

## License

MIT — see [LICENSE](LICENSE).
