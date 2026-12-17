//! Le relief lointain d'Aethéria (dessous, dessus, bâtiments, ponts) : son poids et le temps de le bâtir.
fn main() { let g = alw_core::gen::WorldGen::new(20261104); let c = alw_core::aetheria::DIMS[0].center; let _ = alw_core::aetheria::cadastre();
    let t = std::time::Instant::now(); let (d, n) = alw_core::mesher::far_mesh(&g, c[0] / 32, c[1] / 32, 6); println!("far : {n} sommets, {} octets, {:?}", d.len(), t.elapsed()); }
