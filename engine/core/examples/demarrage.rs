//! Le temps de préparer ce que le jeu calcule au lancement : les matières (textures) et les modèles.
fn main() { for px in [128usize, 256] { let t = std::time::Instant::now(); let x = alw_core::textures::build_textures(px); println!("matières {px} px : {:.1} s ({} calques)", t.elapsed().as_secs_f64(), x.layers); }
    let t = std::time::Instant::now(); let _m = alw_core::actors::Models::build(); println!("modèles : {:.1} s", t.elapsed().as_secs_f64()); }
