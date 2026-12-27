use harmony_core::cadence::cadence_regularity;
use harmony_core::flow_state::{FlowState, FlowStateDetector};
use harmony_core::protector::{FlowStateProtector, ProtectionAction};
use harmony_core::{PhiWeights, compute_phi};

fn jittered(n: usize, jitter: f64) -> Vec<f64> {
    let mut s = 0x2545_f491_4f6c_dd1du64;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            1.0 + jitter * ((s % 2001) as f64 / 1000.0 - 1.0)
        })
        .collect()
}

#[test]
fn a_steady_rhythm_with_tiny_jitter_is_flow() {
    for jitter in [1e-9, 0.001, 0.02] {
        let phi = compute_phi(&jittered(64, jitter), 0.0, &PhiWeights::default());
        assert!(phi < 0.05, "jitter {jitter}: {phi}");
    }
    let phi = compute_phi(&jittered(64, 0.9), 0.0, &PhiWeights::default());
    assert!(phi > 0.2, "{phi}");
}

#[test]
fn missing_or_impossible_input_is_never_flow() {
    let w = PhiWeights::default();
    for bad in [
        vec![1.0],
        vec![0.0; 20],
        vec![-1.0; 20],
        vec![f64::NAN; 20],
        vec![1.0, f64::INFINITY, 1.0],
    ] {
        assert_eq!(compute_phi(&bad, 0.0, &w), 1.0, "{bad:?}");
    }
    assert_eq!(compute_phi(&[1.0; 20], f64::NAN, &w), 1.0);
    assert_eq!(cadence_regularity(&[-1.0, -1.0]), 0.0);
}

#[test]
fn flow_needs_consecutive_low_readings() {
    let mut d = FlowStateDetector::new();
    for _ in 0..9 {
        d.observe(0.08);
    }
    // Five low readings are not ten, whatever came before them.
    for _ in 0..5 {
        d.observe(0.01);
    }
    assert_ne!(d.state(), FlowState::InFlow);
}

#[test]
fn no_protection_step_is_lost() {
    let mut p = FlowStateProtector::new();
    // Engaging deep in flow returns one action; all four are in force.
    assert_eq!(p.on_phi_update(0.001), Some(ProtectionAction::LockTempo));
    assert_eq!(p.escalation_level(), 4);
    assert_eq!(
        p.active_actions(),
        [
            ProtectionAction::LockTempo,
            ProtectionAction::ReduceAgentActivity,
            ProtectionAction::ClearNonUrgent,
            ProtectionAction::SuppressNotifications,
        ]
    );
    p.force_release();
    assert!(p.active_actions().is_empty());
}
