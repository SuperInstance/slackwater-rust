use flux_core::{EisensteinCoord, ErrorMask};

fn main() {
    let a = EisensteinCoord::new(3, -2);
    let b = EisensteinCoord::new(1, 4);
    println!("a={a:?} b={b:?} origin={:?}", EisensteinCoord::ORIGIN);
    println!("flow mask is empty: {}", ErrorMask::FLOW.is_flow());
}
