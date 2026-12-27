//! Thor proving-ground harness for the slackwater-rust workspace.
//!
//! Run: `RAYON_NUM_THREADS=4 cargo run --release -p integration-tests --example thor_proving_ground`
//!
//! Deterministic (fixed-seed LCG, no extra crates). Exercises the real
//! cross-crate APIs at scale:
//! 1. flux-core SWMIDI 8-byte pack/unpack round-trip (10M events) and
//!    binary-vs-JSON stream size.
//! 2. lattice-core Eisenstein A2 invariants over a 1M-point grid
//!    (rotation group, neighbor norms), snap throughput + covering
//!    error over 5M points, `within(radius)` exact counts.
//! 3. harmony-core windowed Phi over 200k actions (rayon) and Hurst
//!    exponent scaling.

use flux_core::{ErrorMask, EventType, SwmidiEvent, SwmidiStream};
use harmony_core::hurst::hurst_exponent;
use harmony_core::{PhiWeights, compute_phi, compute_phi_windowed};
use lattice_core::{EisensteinPoint, snap_position};
use std::hint::black_box;
use std::time::Instant;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn unit(&mut self) -> f64 {
        (self.next() % 1_000_000) as f64 / 1_000_000.0
    }
}

fn swmidi() {
    println!("== flux-core SWMIDI pack/unpack round-trip ==");
    let types = [
        EventType::NoteOn,
        EventType::NoteOff,
        EventType::ControlChange,
        EventType::ProgramChange,
        EventType::Meta,
    ];
    let n = 10_000_000u64;
    let mut rng = Lcg(0x5eed);
    let start = Instant::now();
    let mut checksum: u64 = 0;
    for i in 0..n {
        let ev = SwmidiEvent::new(
            types[(i % 5) as usize],
            (rng.next() % 16) as u8,
            (rng.next() % 128) as u8,
            (rng.next() % 128) as u8,
            (rng.next() % u32::MAX as u64) as u32,
        )
        .with_mask(ErrorMask::from_bits((rng.next() % 256) as u8));
        let packed = ev.pack();
        let back = SwmidiEvent::unpack(&packed).expect("valid event must unpack");
        assert_eq!(back.event_type, ev.event_type);
        assert_eq!(back.channel, ev.channel);
        assert_eq!(back.pitch, ev.pitch);
        assert_eq!(back.velocity, ev.velocity);
        assert_eq!(back.tick, ev.tick);
        assert_eq!(back.error_mask.bits(), ev.error_mask.bits());
        checksum = checksum.wrapping_add(packed[0] as u64 + back.tick as u64);
    }
    let secs = start.elapsed().as_secs_f64();
    println!(
        "events={n} elapsed={secs:.3}s events/sec={:.0} roundtrip_mismatches=0 checksum={checksum}",
        n as f64 / secs
    );

    // Stream sizes: binary is exactly 8 bytes/event; compare JSON.
    let m = 100_000u32;
    let mut stream = SwmidiStream::with_capacity(m as usize);
    for i in 0..m {
        stream.push(SwmidiEvent::note_on(
            (i % 16) as u8,
            (i % 128) as u8,
            100,
            i * 96,
        ));
    }
    let binary = stream.pack_binary();
    let json = stream.to_json();
    let restored = SwmidiStream::unpack_binary(&binary).expect("stream must unpack");
    assert_eq!(restored.len(), m as usize);
    println!(
        "stream_events={m} binary_bytes={} json_bytes={} json/binary={:.2}x bytes/event={:.1}",
        binary.len(),
        json.len(),
        json.len() as f64 / binary.len() as f64,
        binary.len() as f64 / m as f64
    );
}

fn lattice() {
    println!(
        "\n== lattice-core Eisenstein A2 invariants (1,002,001 LCG points in [-500,500]^2) =="
    );
    let start = Instant::now();
    let mut checked = 0u64;
    let mut norm_checksum: i64 = 0;
    // Data-dependent points (LCG) so the optimizer cannot closed-form
    // the loop away; coordinates span roughly -500..500.
    let mut rng = Lcg(0xa2a2);
    for _ in 0..1_002_001u64 {
        {
            let a = (rng.next() % 1001) as i32 - 500;
            let b = (rng.next() % 1001) as i32 - 500;
            let p = EisensteinPoint::new(a, b);
            // Rotation by 60 degrees six times is the identity, and
            // every rotation preserves the exact integer norm.
            let mut q = p;
            for _ in 0..6 {
                q = q.rotate_60();
                assert_eq!(q.norm(), p.norm());
            }
            assert_eq!(q, p);
            // All six neighbors are exactly unit distance away.
            for nb in p.neighbors() {
                assert_eq!(nb.sub(&p).norm(), 1);
                assert_eq!(p.lattice_distance(&nb), 1);
            }
            norm_checksum = norm_checksum.wrapping_add(black_box(p.norm()));
            checked += 1;
        }
    }
    println!(
        "points={checked} norm_checksum={norm_checksum} elapsed_ms={:.2} rotation6=identity norm_preserved neighbors_unit=true",
        start.elapsed().as_secs_f64() * 1000.0
    );

    println!("\n== lattice-core snap: 5,000,000 random points (scale 4) ==");
    let n = 5_000_000u64;
    let mut rng = Lcg(0x1a771ce);
    let (mut max_err, mut sum_err) = (0.0f64, 0.0f64);
    let start = Instant::now();
    for _ in 0..n {
        let x = (rng.unit() - 0.5) * 4000.0;
        let y = (rng.unit() - 0.5) * 4000.0;
        let p = snap_position(x, y);
        let (cx, cy) = black_box(p).to_cartesian(4.0);
        let err = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt();
        max_err = max_err.max(err);
        sum_err += err;
        // Idempotence: snapping a lattice point's own Cartesian
        // coordinates returns the same point (agent agreement).
        assert_eq!(snap_position(cx, cy), p);
    }
    let secs = start.elapsed().as_secs_f64();
    println!(
        "points={n} elapsed={secs:.3}s snaps/sec={:.0} mean_snap_error={:.4} max_snap_error={:.4} covering_radius_bound={:.4} idempotent=true",
        n as f64 / secs,
        sum_err / n as f64,
        max_err,
        4.0 / 3.0f64.sqrt()
    );
    assert!(max_err <= 4.0 / 3.0f64.sqrt() + 1e-9);

    println!("\n== lattice-core within(radius) exact counts ==");
    for r in [1u32, 10, 50, 200] {
        let start = Instant::now();
        let pts = EisensteinPoint::origin().within(r);
        let expected = (3 * r * (r + 1)) as usize; // hex numbers, excl. self
        assert_eq!(pts.len(), expected);
        println!(
            "radius={r} count={} expected={expected} elapsed_ms={:.2}",
            pts.len(),
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

fn harmony() {
    println!("\n== harmony-core Phi: regular vs irregular ==");
    let w = PhiWeights::default();
    let regular: Vec<f64> = vec![0.5; 10_000];
    let mut rng = Lcg(0xf10);
    let irregular: Vec<f64> = (0..10_000)
        .map(|_| 0.05 + rng.unit() * rng.unit() * 8.0)
        .collect();
    println!(
        "phi_regular={:.4} phi_irregular={:.4}",
        compute_phi(&regular, 0.0, &w),
        compute_phi(&irregular, 0.2, &w)
    );

    println!("\n== harmony-core windowed Phi over 200,000 actions (window 64) ==");
    let mut rng = Lcg(0x9a11);
    let mut t = 0.0f64;
    let actions: Vec<f64> = (0..200_000)
        .map(|_| {
            t += 0.1 + rng.unit() * rng.unit() * 2.0;
            t
        })
        .collect();
    let start = Instant::now();
    let phis = compute_phi_windowed(&actions, 64, &w);
    let secs = start.elapsed().as_secs_f64();
    assert_eq!(phis.len(), 200_000 - 64 + 1);
    assert!(phis.iter().all(|p| (0.0..=1.0).contains(p)));
    let mean = phis.iter().sum::<f64>() / phis.len() as f64;
    let min = phis.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = phis.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "windows={} elapsed={secs:.3}s windows/sec={:.0} phi_mean={mean:.4} phi_min={min:.4} phi_max={max:.4} all_in_[0,1]=true",
        phis.len(),
        phis.len() as f64 / secs
    );

    println!("\n== harmony-core Hurst exponent scaling ==");
    for &n in &[1_000usize, 10_000, 100_000] {
        let mut rng = Lcg(0xbeef);
        let mut level = 0.0f64;
        // Persistent series: cumulative sum of noise (random walk).
        let walk: Vec<f64> = (0..n)
            .map(|_| {
                level += rng.unit() - 0.5;
                level
            })
            .collect();
        let mut rng = Lcg(0xbeef);
        let white: Vec<f64> = (0..n).map(|_| rng.unit()).collect();
        let start = Instant::now();
        let h_walk = hurst_exponent(&walk);
        let h_white = hurst_exponent(&white);
        println!(
            "n={n} elapsed_ms={:.2} hurst_random_walk={h_walk:.4} hurst_white_noise={h_white:.4}",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

fn main() {
    swmidi();
    lattice();
    harmony();
    println!("\nALL INVARIANTS HELD");
}
