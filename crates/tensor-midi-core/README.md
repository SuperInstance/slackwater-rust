# tensor-midi-core

Tensor-MIDI core: 12-pulse conversation-as-jazz engine — sentiment analysis, jazz dynamics, conversation capture on a 96 PPQ grid.

Part of the [slackwater-rust](https://github.com/SuperInstance/slackwater-rust)
workspace. Measured at scale on a Jetson AGX Thor — see
`docs/THOR-PROVING-GROUND.md` in the repository.

## License

MIT

## Install

```toml
[dependencies]
tensor-midi-core = "0.1"
```

## Example

```rust
use tensor_midi_core::{BeatClock, PULSES_PER_BAR, TICKS_PER_BAR};

fn main() {
    let mut clock = BeatClock::new();
    clock.advance(TICKS_PER_BAR);
    println!("{PULSES_PER_BAR} pulses/bar, tick now {}", clock.tick());
}
```

Run it with `cargo run --example basic`. Full API: <https://docs.rs/tensor-midi-core>.

## Limitations

Sentiment/jazz analysis is a deterministic heuristic over text and event streams, not a trained model; treat labels as musical signals, not ground truth about people. The ring buffer is fixed-capacity and drops the oldest events.

## Slackwater stack

Part of the Slackwater Rust workspace; sibling crates: [slackwater-flux-core](https://crates.io/crates/slackwater-flux-core) · [swmidi](https://crates.io/crates/swmidi) · [tempo-core](https://crates.io/crates/tempo-core) · [slackwater-lattice-core](https://crates.io/crates/slackwater-lattice-core) · [tminus-core](https://crates.io/crates/tminus-core) · [harmony-core](https://crates.io/crates/harmony-core) · [perception-core](https://crates.io/crates/perception-core) · [tensor-midi-core](https://crates.io/crates/tensor-midi-core).
Handoffs: `swmidi` is the 8-byte wire format, `tempo-core` owns the
96-PPQ tick clock, `slackwater-flux-core` carries exact coordinates and
the error mask, and the remaining layers consume those shared types.

## License

MIT — see [LICENSE](LICENSE).
