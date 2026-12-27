use tensor_midi_core::{BeatClock, PULSES_PER_BAR, TICKS_PER_BAR};

fn main() {
    let mut clock = BeatClock::new();
    clock.advance(TICKS_PER_BAR);
    println!("{PULSES_PER_BAR} pulses/bar, tick now {}", clock.tick());
}
