//! Les habitants de la capitale : combien, de quelle sorte, et le temps qu'il faut pour les tirer.
fn main() { let t = std::time::Instant::now(); let f = alw_core::aeth_pnj::population(); println!("{} habitants en {:.1} s", f.len(), t.elapsed().as_secs_f64());
    let mut c = [0usize; 20]; for w in &f { c[w.kind as usize] += 1; } for (k, n) in c.iter().enumerate() { if *n > 0 { println!("{:4} {}", n, alw_core::aeth_pnj::NAMES.get(k).unwrap_or(&"?")); } } }
