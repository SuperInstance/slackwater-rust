# tminus-core

Layer 5 of the Slackwater stack: prediction and calibration math for anticipatory state tracking (INT8 calibration signal).

Part of the [slackwater-rust](https://github.com/SuperInstance/slackwater-rust)
workspace. Measured at scale on a Jetson AGX Thor — see
`docs/THOR-PROVING-GROUND.md` in the repository.

## License

MIT

## Install

```toml
[dependencies]
tminus-core = "0.1"
```

## Example

```rust
use tminus_core::TMinusEngine;

fn main() {
    let mut engine = TMinusEngine::default_engine();
    let first = engine.observe(0, 100);
    let second = engine.observe(96, 104);
    println!("calibration {first:?} then {second:?}");
    println!("prediction: {:?}", engine.predict(192));
}
```

Run it with `cargo run --example basic`. Full API: <https://docs.rs/tminus-core>.

## Limitations

Prediction is exponential-smoothing over a bounded history window; it assumes roughly steady rates and degrades under abrupt regime changes. Calibration is a signal, not a scheduler.

## Slackwater stack

Part of the Slackwater Rust workspace; sibling crates: [slackwater-flux-core](https://crates.io/crates/slackwater-flux-core) · [swmidi](https://crates.io/crates/swmidi) · [tempo-core](https://crates.io/crates/tempo-core) · [slackwater-lattice-core](https://crates.io/crates/slackwater-lattice-core) · [tminus-core](https://crates.io/crates/tminus-core) · [harmony-core](https://crates.io/crates/harmony-core) · [perception-core](https://crates.io/crates/perception-core) · [tensor-midi-core](https://crates.io/crates/tensor-midi-core).
Handoffs: `swmidi` is the 8-byte wire format, `tempo-core` owns the
96-PPQ tick clock, `slackwater-flux-core` carries exact coordinates and
the error mask, and the remaining layers consume those shared types.

## License

MIT — see [LICENSE](LICENSE).
