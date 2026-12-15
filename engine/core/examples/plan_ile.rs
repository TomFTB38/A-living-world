//! Le plan de l'île d'Aethéria vu du ciel, sans bâtir les morceaux : les terrasses (plus claires en haut), les voies, les
//! rues, les jardins, les bâtiments du plan cadastral (couleur de leur quartier). Écrit `plan_ile.ppm` et
//! `docs/aetheria/cadastre.csv` (si on lui donne `csv`) ; donne le temps de construction du plan et les comptes.
use alw_core::aetheria as ae;
fn main() {
    let t = std::time::Instant::now(); let cad = ae::cadastre(); println!("plan construit en {:.1} s : {} bâtiments", t.elapsed().as_secs_f64(), cad.len());
    let (ru, rw) = (660i32, 560i32); let (nu, nw) = ((2 * ru) as usize, (2 * rw) as usize); let mut img = vec![0u8; nu * nw * 3];
    const COUL: [[u8; 3]; 12] = [[40, 60, 200], [80, 200, 230], [230, 120, 200], [240, 180, 40], [230, 90, 60], [170, 100, 50], [60, 160, 230], [120, 120, 130], [170, 90, 220], [150, 110, 240], [60, 170, 60], [60, 220, 220]];
    let mut n_q = [0usize; 12]; let mut aire = [0i64; 12];
    for w in -rw..rw { for u in -ru..ru { let i = ((w + rw) as usize * nu + (u + ru) as usize) * 3;
        let col = match ae::capital_top(u as f64 + 0.5, w as f64 + 0.5) { None => [12, 14, 30], Some((t, voie)) => { let k = 0.55 + 0.45 * ((t as f32 - 22.0) / 40.0);
            let base: [f32; 3] = if voie { [0.85, 0.82, 0.7] } else if ae::street(u, w) > 0 { [0.7, 0.68, 0.62] } else if ae::jardin(u, w) { [0.3, 0.62, 0.3] } else { [0.55, 0.55, 0.58] };
            [(base[0] * k * 255.0) as u8, (base[1] * k * 255.0) as u8, (base[2] * k * 255.0) as u8] } };
        img[i..i + 3].copy_from_slice(&col); } }
    for b in cad { let q = (b.quartier as usize).saturating_sub(1); n_q[q] += 1; aire[q] += ((b.r[2] - b.r[0] + 1) * (b.r[3] - b.r[1] + 1)) as i64;
        for w in b.r[1]..=b.r[3] { for u in b.r[0]..=b.r[2] { if u < -ru || w < -rw || u >= ru || w >= rw { continue; } let i = ((w + rw) as usize * nu + (u + ru) as usize) * 3;
            let edge = u == b.r[0] || u == b.r[2] || w == b.r[1] || w == b.r[3]; let c = COUL[q]; let c = if edge { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c }; img[i..i + 3].copy_from_slice(&c); } }
        let (fu, fw) = (b.acces[0], b.acces[1]); if fu >= -ru && fw >= -rw && fu < ru && fw < rw { let i = ((fw + rw) as usize * nu + (fu + ru) as usize) * 3; img[i..i + 3].copy_from_slice(&[255, 255, 255]); } }
    for (k, q) in ae::QUARTIERS.iter().enumerate() { println!("{:2} {:16} {:4} bâtiments, {:6} m² bâtis", q.0, q.1, n_q[k], aire[k]); }
    let mut tot = 0i64; let mut ile = 0i64; for w in -rw..rw { for u in -ru..ru { if ae::capital_top(u as f64 + 0.5, w as f64 + 0.5).is_some() { ile += 1; } } } for a in aire { tot += a; }
    println!("surface de l'île {ile}, bâtie {tot} ({:.0} %)", 100.0 * tot as f64 / ile as f64);
    let mut out = format!("P6\n{nu} {nw}\n255\n").into_bytes(); out.extend(img); std::fs::write("plan_ile.ppm", out).unwrap();
    if std::env::args().any(|a| a == "csv") { let mut s = String::from("instance;patron;variante;quartier;u0;w0;u1;w1;sol;hauteur;facade;acces_u;acces_w;nom\n");
        for b in cad { s += &format!("I{:04};{};{};{};{};{};{};{};{};{};{};{};{};{}\n", b.num, b.pat, b.var, ae::QUARTIERS[(b.quartier as usize).saturating_sub(1)].1, b.r[0], b.r[1], b.r[2], b.r[3], b.y, b.h, ["sud", "est", "nord", "ouest"][b.rot as usize % 4], b.acces[0], b.acces[1], b.alias.unwrap_or("")); }
        std::fs::write("../../docs/aetheria/cadastre.csv", s).unwrap(); }
}
