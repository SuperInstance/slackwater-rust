use tempo_core::{BeatClock, TempoMap};

fn main() {
    let mut clock = BeatClock::new();
    clock.advance(96);
    let map = TempoMap::with_bpm(120.0);
    println!("tick={} us={}", clock.tick(), map.tick_to_us(clock.tick()));
}
