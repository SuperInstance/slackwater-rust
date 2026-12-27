# swmidi

Standalone SWMIDI wire-format codec: encode/decode the fixed 8-byte Tensor-MIDI event format without the full constraint engine.

Part of the [slackwater-rust](https://github.com/SuperInstance/slackwater-rust)
workspace. Measured at scale on a Jetson AGX Thor — see
`docs/THOR-PROVING-GROUND.md` in the repository.

## License

MIT

## Install

```toml
[dependencies]
swmidi = "0.1"
```

## Example

```rust
use swmidi::{EventType, SwmidiEvent};

fn main() {
    let event = SwmidiEvent::new(EventType::NoteOn, 0, 60, 96, 0, 192);
    let bytes = event.encode();
    let decoded = SwmidiEvent::decode(&bytes).expect("round-trip decode");
    println!("{event:?} -> {bytes:?} -> {decoded:?}");
    assert_eq!(event, decoded);
}
```

Run it with `cargo run --example basic`. Full API: <https://docs.rs/swmidi>.

## Limitations

The format is fixed at 8 bytes: channel/pitch/velocity are 4/7/7-bit fields and tick is u32 at 96 PPQ, so values outside those ranges cannot be represented. It is a wire codec only — no transport, timing, or MIDI device I/O.

## Slackwater stack

Part of the Slackwater Rust workspace; sibling crates: [slackwater-flux-core](https://crates.io/crates/slackwater-flux-core) · [swmidi](https://crates.io/crates/swmidi) · [tempo-core](https://crates.io/crates/tempo-core) · [slackwater-lattice-core](https://crates.io/crates/slackwater-lattice-core) · [tminus-core](https://crates.io/crates/tminus-core) · [harmony-core](https://crates.io/crates/harmony-core) · [perception-core](https://crates.io/crates/perception-core) · [tensor-midi-core](https://crates.io/crates/tensor-midi-core).
Handoffs: `swmidi` is the 8-byte wire format, `tempo-core` owns the
96-PPQ tick clock, `slackwater-flux-core` carries exact coordinates and
the error mask, and the remaining layers consume those shared types.

## License

MIT — see [LICENSE](LICENSE).
