use swmidi::{EventType, SwmidiEvent};

fn main() {
    let event = SwmidiEvent::new(EventType::NoteOn, 0, 60, 96, 0, 192);
    let bytes = event.encode();
    let decoded = SwmidiEvent::decode(&bytes).expect("round-trip decode");
    println!("{event:?} -> {bytes:?} -> {decoded:?}");
    assert_eq!(event, decoded);
}
