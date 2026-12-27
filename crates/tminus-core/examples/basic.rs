use tminus_core::TMinusEngine;

fn main() {
    let mut engine = TMinusEngine::default_engine();
    let first = engine.observe(0, 100);
    let second = engine.observe(96, 104);
    println!("calibration {first:?} then {second:?}");
    println!("prediction: {:?}", engine.predict(192));
}
