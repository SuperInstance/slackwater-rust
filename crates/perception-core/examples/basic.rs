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
