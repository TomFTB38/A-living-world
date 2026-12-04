//! Les voxels des douze archétypes d'habitants d'Aethéria, pour les dessiner de face, de côté et de dos (outil de contrôle).
fn main() { for k in 0..15 { for (x, y, z, c, g) in alw_core::aeth_pnj::voxels(k) { println!("{k} {x} {y} {z} {:.3} {:.3} {:.3} {}", c[0], c[1], c[2], g as u8); } } }
