use rand::Rng;
use std::f64::consts::PI;

fn main() {
    let N: u64 = 1_000_000;
    let mut inside: u64 = 0;
    let mut outside: u64 = 0;

    let mut rng = rand::rng();

    for _ in 0..N {
        let x: f64 = rng.random();
        let y: f64 = rng.random();
        if x*x + y*y <= 1.0 {
            inside += 1;
        } else {
            outside += 1;
        }
    }
    let ratio = (inside as f64) / (N as f64);
    let pi_estimate = 4.0 * ratio;

    println!("Estimated π: {}", 4.0 * ratio);
    println!("Actual π: {}", PI);
    println!("Error: {}", (4.0 * ratio - PI).abs());
    println!("Inside: {}", inside);
    println!("Outside: {}", outside);
}
