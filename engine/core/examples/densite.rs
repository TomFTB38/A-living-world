//! Combien de lieux (donjons, ruines, camps…) dans un carré de 3 km de côté autour de l'origine.
use alw_core::gen::WorldGen;
fn main() { let w = WorldGen::new(20261104); let all = w.places_near(-38.0, 0.0, 3200.0); let mut by: std::collections::BTreeMap<&str, usize> = Default::default(); for p in &all { *by.entry(p.kind.name()).or_default() += 1; }
    println!("{} lieux à moins de 3 200 m (≈ un tous les {:.0} m)", all.len(), (std::f64::consts::PI * 3200.0f64.powi(2) / all.len().max(1) as f64).sqrt()); for (k, n) in by { println!("  {n:3} {k}"); } }
