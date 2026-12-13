//! La capitale d'Aethéria reconstruite : les patrons bâtis de la galerie (aetheria::GALERIE) respectent les dimensions
//! du catalogue et rien n'y flotte. (L'accès à pied et les vues : engine/tools/patron.py.)
use alw_core::{aetheria as ae, aeth_patrons::capitale::{patron, REGISTRE}, blocks::*, gen::WorldGen};
use std::collections::{HashMap, HashSet, VecDeque};

#[test]
fn le_registre_tient_les_cinquante_patrons() {
    assert_eq!(REGISTRE.len(), 50); for (i, p) in REGISTRE.iter().enumerate() { assert_eq!(p.id, format!("B{:02}", i + 1)); assert!(!p.planches.is_empty(), "{} : une planche de référence", p.id); }
    assert_eq!(patron("B12").unwrap().dims, (7, 9, 6)); assert_eq!(patron("B49").unwrap().dims, (80, 80, 98));
}

#[test]
fn les_patrons_batis_respectent_le_catalogue() {
    let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let mut cache = HashMap::new();
    for (k, (id, var)) in ae::GALERIE.iter().enumerate() {
        let (l, d, h) = patron(id).unwrap().dims; let s = ae::galerie_spot(k);
        let mut get = |u: i32, v: i32, w: i32| -> Id { let (x, y, z) = (c[0] + s[0] + u, s[1] + 1 + v, c[1] + s[2] + w); let ch = cache.entry((x.div_euclid(32), z.div_euclid(32))).or_insert_with(|| g.gen_world(x.div_euclid(32), z.div_euclid(32))); ch[idx(x.rem_euclid(32) as usize, y as usize, z.rem_euclid(32) as usize)] };
        let mut pts = HashSet::new();
        for v in 0..h + 4 { for w in -3..d + 3 { for u in -3..l + 3 { if get(u, v, w) != 0 { pts.insert((u, v, w)); } } } }
        for &(u, v, w) in &pts { let n = BLOCKS[get(u, v, w) as usize].name; assert!((0..l).contains(&u) && (0..d).contains(&w) && (v <= h || n == "chimney_pot"), "{id}{} : {n} en ({u}, {v}, {w}) hors de {l} × {d} × {h}", var.nom()); }
        // rien ne flotte : tout tient au sol par une chaîne de blocs voisins
        let mut tenu: HashSet<(i32, i32, i32)> = pts.iter().filter(|p| p.1 == 0).copied().collect(); let mut q: VecDeque<_> = tenu.iter().copied().collect();
        while let Some((u, v, w)) = q.pop_front() { for (du, dv, dw) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] { let n = (u + du, v + dv, w + dw); if pts.contains(&n) && tenu.insert(n) { q.push_back(n); } } }
        let fl: Vec<_> = pts.difference(&tenu).take(5).map(|p| (BLOCKS[get(p.0, p.1, p.2) as usize].name, *p)).collect(); assert!(fl.is_empty(), "{id}{} : flotte {fl:?}", var.nom());
        // la porte d'entrée, au milieu de la façade (à un bloc près : B16 la centre sur le logis, sans l'escalier extérieur),
        // au-dessus du soubassement
        // (les demeures sur soubassement l'ont plus haut et en retrait du perron : couches 1 à 4, rangs d - 7 à d - 2 : B09 l'abrite derrière son portique ; B11 la pose sur sa grande terrasse ; le puits d'Éther B49, sur son socle haut de 12, au fond de son grand escalier : jusqu'à h / 8 de haut et d / 4 en retrait, couche 6)
        let fw = d - 2; assert!((l / 2 - 1..=l / 2 + 1).any(|u| (1..=6.max(h / 8)).any(|v| (fw - 5.max(d / 4)..=fw).any(|w| BLOCKS[get(u, v, w) as usize].name.starts_with("door")))), "{id} : la porte d'entrée");
    }
}
