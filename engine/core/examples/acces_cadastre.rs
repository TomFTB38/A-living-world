//! Vérifie que chaque bâtiment de la capitale a son seuil sur un endroit où l'on marche, relié au réseau des rues (une
//! composante d'au moins 300 cases au même niveau) : `cargo run --release --example acces_cadastre`.
use alw_core::aetheria as ae;
fn main() {
    let cad = ae::cadastre(); let (r, n) = (760i32, 1521usize);
    // (les avenues aussi : on y marche, à leur hauteur)
    let lv = |u: i32, w: i32| { let k = ae::walk_level(u, w); if k >= 0 { k } else { match ae::capital_top(u as f64 + 0.5, w as f64 + 0.5) { Some((t, true)) => t.round() as i8, _ => -1 } } };
    let mut comp = vec![0u32; n * n]; let mut taille = vec![0usize]; let idx = |u: i32, w: i32| ((w + r) as usize) * n + (u + r) as usize;
    for w in -r + 1..r { for u in -r + 1..r { if lv(u, w) < 0 || comp[idx(u, w)] != 0 { continue; } let c = taille.len() as u32; let y = lv(u, w); let mut pile = vec![(u, w)]; comp[idx(u, w)] = c; let mut k = 0;
        while let Some((a, b)) = pile.pop() { k += 1; for (da, db) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, z) = (a + da, b + db); if x.abs() >= r || z.abs() >= r || comp[idx(x, z)] != 0 || lv(x, z) != y { continue; } comp[idx(x, z)] = c; pile.push((x, z)); } }
        taille.push(k); } }
    let (mut ok, mut seuil_hors, mut isole) = (0, 0, 0);
    for i in cad { let [a, b] = i.acces; if a.abs() >= r || b.abs() >= r { continue; }
        let c = comp[idx(a, b)]; let voisin = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(da, db)| comp[idx(a + da, b + db)]).find(|&c| c != 0);
        match voisin.or(if c != 0 { Some(c) } else { None }) { None => { seuil_hors += 1; if seuil_hors <= 400 { eprintln!("seuil hors des chemins : {} {:?}", i.pat, i.acces); } }
            Some(c) if taille[c as usize] < 300 => { isole += 1; if isole <= 400 { eprintln!("seuil isolé ({} cases) : {} {:?}", taille[c as usize], i.pat, i.acces); } }
            _ => ok += 1 } }
    println!("{} bâtiments : {ok} reliés aux rues, {seuil_hors} seuils hors des chemins, {isole} isolés", cad.len());
}
