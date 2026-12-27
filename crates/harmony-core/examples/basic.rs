use harmony_core::{PhiWeights, compute_phi};

fn main() {
    let regular: Vec<f64> = (0..32).map(|i| i as f64 * 0.5).collect();
    let phi = compute_phi(&regular, 0.0, &PhiWeights::default());
    println!("phi for a steady rhythm: {phi:.4}");
}
