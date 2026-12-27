# tempo-core

Layer 3 of the Slackwater stack: BeatClock (96 PPQ), TempoMap, and musical position tracking with integer-microsecond tempo math.

Part of the [slackwater-rust](https://github.com/SuperInstance/slackwater-rust)
workspace. Measured at scale on a Jetson AGX Thor — see
`docs/THOR-PROVING-GROUND.md` in the repository.

## License

MIT

## Install

```toml
[dependencies]
tempo-core = "0.1"
```

## Example

```rust
use tempo_core::{BeatClock, TempoMap};

fn main() {
    let mut clock = BeatClock::new();
    clock.advance(96);
    let map = TempoMap::with_bpm(120.0);
    println!("tick={} us={}", clock.tick(), map.tick_to_us(clock.tick()));
}
```

Run it with `cargo run --example basic`. Full API: <https://docs.rs/tempo-core>.

## Limitations

Tempo math is integer microseconds at 96 PPQ; sub-tick timing and audio-clock synchronization are out of scope. The clock is monotonic by design and cannot seek backwards.

## Slackwater stack

Part of the Slackwater Rust workspace; sibling crates: [slackwater-flux-core](https://crates.io/crates/slackwater-flux-core) · [swmidi](https://crates.io/crates/swmidi) · [tempo-core](https://crates.io/crates/tempo-core) · [slackwater-lattice-core](https://crates.io/crates/slackwater-lattice-core) · [tminus-core](https://crates.io/crates/tminus-core) · [harmony-core](https://crates.io/crates/harmony-core) · [perception-core](https://crates.io/crates/perception-core) · [tensor-midi-core](https://crates.io/crates/tensor-midi-core).
Handoffs: `swmidi` is the 8-byte wire format, `tempo-core` owns the
96-PPQ tick clock, `slackwater-flux-core` carries exact coordinates and
the error mask, and the remaining layers consume those shared types.

## License

MIT — see [LICENSE](LICENSE).
