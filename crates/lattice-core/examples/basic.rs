use lattice_core::EisensteinPoint;

fn main() {
    let p = EisensteinPoint::new(2, -1);
    println!("point={p:?} norm={}", p.norm());
}
