//! Les coins d'une zone d'Aethéria, en coordonnées locales (pour l'inspecter avec vue_aetheria) : `zone_info <zone>` ;
//! `zone_info batiments` : pour chaque sorte de bâtiment, l'exemplaire le plus proche du palais (sa distance, son emprise).
fn main() { let n = std::env::args().nth(1).unwrap(); let c = alw_core::aetheria::DIMS[0].center;
    if n == "batiments" { let p = alw_core::aetheria::PALACE; let mut v = Vec::new();
        for m in alw_core::aeth_patrons::MODELS.iter() { if let Some((r, y, h)) = alw_core::aetheria::placed_near(m.name, p) { let (cx, cz) = ((r[0] + r[2]) / 2 - p[0], (r[1] + r[3]) / 2 - p[1]); v.push((((cx * cx + cz * cz) as f64).sqrt() as i32, m.name, r, y, h)); } }
        v.sort(); for x in v.iter().take(30) { println!("{x:?}"); } return; }
    let (a, b) = alw_core::aetheria::zone(&n).expect("zone inconnue"); println!("{:?} {:?}", [a[0] - c[0], a[1], a[2] - c[1]], [b[0] - c[0], b[1], b[2] - c[1]]); }
