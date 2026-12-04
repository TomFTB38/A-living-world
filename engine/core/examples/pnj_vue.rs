//! Combien d'habitants autour d'un point (local) d'Aethéria, et lesquels seraient dessinés (outil de contrôle).
fn main() { let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let c = alw_core::aetheria::DIMS[0].center;
    let (x, z) = (c[0] as f64 + a[0], c[1] as f64 + a[1]); let f = alw_core::aeth_pnj::population();
    for r in [20.0, 40.0, 90.0] { let n: Vec<_> = f.iter().filter(|w| (w.a[0] - x).hypot(w.a[1] - z) < r).collect(); println!("à moins de {r} : {} ({} flâneurs)", n.len(), n.iter().filter(|w| w.roam.is_some()).count()); }
    println!("en tout {} ; création en {:?}", f.len(), { let t = std::time::Instant::now(); let _ = alw_core::aeth_pnj::population(); t.elapsed() }); }
