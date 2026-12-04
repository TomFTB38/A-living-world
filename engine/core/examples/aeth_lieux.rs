//! Les lieux de quête d'Aethéria (outil de contrôle) : où sont-ils, en coordonnées locales.
fn main() { let c = alw_core::aetheria::DIMS[0].center; for z in alw_core::aetheria::ZONES { println!("{z} : {:?}", alw_core::aetheria::zone(z).map(|(a, b)| ([a[0] - c[0], a[1], a[2] - c[1]], [b[0] - c[0], b[1], b[2] - c[1]]))); } println!("refuge {:?}", alw_core::aetheria::refuge()); }
