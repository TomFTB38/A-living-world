//! Carte des niveaux où l'on marche autour d'un point : `voir_marche U W R`.
use alw_core::aetheria as ae;
fn main() { let a: Vec<i32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let (u0, w0, r) = (a[0], a[1], a[2]);
    for w in w0 - r..=w0 + r { let mut s = String::new(); for u in u0 - r..=u0 + r { let k = ae::walk_level(u, w);
        let c = if u == u0 && w == w0 { '@' } else if k >= 0 { (b'a' + (k / 8) as u8) as char } else { match ae::capital_top(u as f64 + 0.5, w as f64 + 0.5) { Some((_, true)) => '=', Some(_) => '.', None => ' ' } }; s.push(c); } println!("{s}"); } }
