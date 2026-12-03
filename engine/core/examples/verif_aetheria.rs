//! Contrôle de la capitale d'Aethéria, dans le monde tel qu'il est généré : les blocs qui flottent (sans lien, de proche
//! en proche, avec la roche de l'île) et les trous d'un bloc dans les murs (de l'air pris entre deux blocs de mur, avec
//! un bloc au-dessus et au-dessous, et de l'air devant et derrière). Écrit la liste et le nombre de chaque défaut.
//! Arguments : demi-côté de la zone, et son centre (local) ; avec ALW_CATALOGUE, la zone du catalogue des patrons.
use alw_core::{aetheria as ae, blocks::*, gen::WorldGen};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let r = a.first().copied().unwrap_or(300); let (ou, ow) = (a.get(1).copied().unwrap_or(0), a.get(2).copied().unwrap_or(0));
    let n = (2 * r) as usize; let h = CH; let g = WorldGen::new(20261104); let c = ae::DIMS[0].center; let (x0, z0) = (c[0] + ou - r, c[1] + ow - r);
    let mut vol = vec![0u16; n * n * h]; let at = |x: usize, y: usize, z: usize| (y * n + z) * n + x;
    for cz in z0.div_euclid(32)..=(z0 + 2 * r).div_euclid(32) { for cx in x0.div_euclid(32)..=(x0 + 2 * r).div_euclid(32) { let v = g.gen_world(cx, cz);
        for z in 0..32 { for x in 0..32 { let (wx, wz) = (cx * 32 + x, cz * 32 + z); let (px, pz) = (wx - x0, wz - z0); if px < 0 || pz < 0 || px >= 2 * r || pz >= 2 * r { continue; }
            for y in 0..h { vol[at(px as usize, y, pz as usize)] = v[idx(x as usize, y, z as usize)]; } } } } }
    let solid = |b: u16| b != 0;
    // 1. ce qui flotte : un parcours depuis la roche du dessous de l'île (les blocs pleins des quatre plus basses couches)
    let mut seen = vec![false; n * n * h]; let mut q = Vec::new();
    for z in 0..n { for x in 0..n { for y in 0..h { let i = at(x, y, z); if solid(vol[i]) { if y < 30 { seen[i] = true; q.push(i); } break; } } } }
    while let Some(i) = q.pop() { let (x, y, z) = (i % n, i / (n * n), (i / n) % n);
        for (dx, dy, dz) in [(1i32, 0i32, 0i32), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] { let (a, b, e) = (x as i32 + dx, y as i32 + dy, z as i32 + dz);
            if a < 0 || e < 0 || b < 0 || a >= n as i32 || e >= n as i32 || b >= h as i32 { continue; } let j = at(a as usize, b as usize, e as usize); if !seen[j] && solid(vol[j]) { seen[j] = true; q.push(j); } } }
    // les groupes flottants
    let mut groups: Vec<(usize, [i32; 3], std::collections::BTreeMap<&str, usize>)> = Vec::new(); let mut done = seen.clone();
    for i in 0..n * n * h { if done[i] || !solid(vol[i]) { continue; } let mut st = vec![i]; done[i] = true; let mut size = 0; let mut names = std::collections::BTreeMap::new(); let first = i;
        while let Some(k) = st.pop() { size += 1; *names.entry(BLOCKS[vol[k] as usize].name.split('@').next().unwrap()).or_insert(0) += 1; let (x, y, z) = (k % n, k / (n * n), (k / n) % n);
            for (dx, dy, dz) in [(1i32, 0i32, 0i32), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] { let (a, b, e) = (x as i32 + dx, y as i32 + dy, z as i32 + dz);
                if a < 0 || e < 0 || b < 0 || a >= n as i32 || e >= n as i32 || b >= h as i32 { continue; } let j = at(a as usize, b as usize, e as usize); if !done[j] && solid(vol[j]) { done[j] = true; st.push(j); } } }
        let (x, y, z) = (first % n, first / (n * n), (first / n) % n); groups.push((size, [x as i32 - r, y as i32, z as i32 - r], names)); }
    groups.sort_by(|a, b| b.0.cmp(&a.0));
    let total: usize = groups.iter().map(|g| g.0).sum(); println!("flottants : {} groupes, {} blocs", groups.len(), total);
    let mut kinds: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for g in &groups { let main = g.2.iter().max_by_key(|e| e.1).map(|e| e.0.to_string()).unwrap_or_default(); let e = kinds.entry(main).or_default(); e.0 += 1; e.1 += g.0; }
    for (k, (a, b)) in &kinds { println!("  {k} : {a} groupes, {b} blocs"); }
    if ae::catalogue_on() { let mut per: std::collections::BTreeMap<&str, (usize, std::collections::BTreeSet<&str>)> = Default::default();
        for g in &groups { let p = [g.1[0] + ou, g.1[2] + ow]; let i = (0..alw_core::aeth_patrons::MODELS.len()).min_by_key(|&i| { let c = ae::catalogue_spot(i); (c[0] - p[0]).pow(2) + (c[2] - p[1]).pow(2) }).unwrap();
            let e = per.entry(alw_core::aeth_patrons::MODELS[i].name).or_default(); e.0 += g.0; for k in g.2.keys() { e.1.insert(k); } }
        for (k, (nb, bl)) in &per { println!("  modèle {k} : {nb} blocs flottants ({:?})", bl.iter().take(6).collect::<Vec<_>>()); } }
    for g in groups.iter().take(25) { println!("  {} blocs en {:?} : {:?}", g.0, g.1, g.2.iter().take(5).collect::<Vec<_>>()); }
    // 2. les trous d'un bloc dans les murs (hors fenêtres, portes et verres : de l'air)
    let mut holes: std::collections::BTreeMap<String, usize> = Default::default(); let mut list = Vec::new();
    let wall = |b: u16| solid(b) && BLOCKS[b as usize].shape == Shape::Cube;
    for y in 1..h - 1 { for z in 1..n - 1 { for x in 1..n - 1 { let i = at(x, y, z); if vol[i] != 0 { continue; }
        let up = wall(vol[at(x, y + 1, z)]) && wall(vol[at(x, y - 1, z)]);
        let in_x = wall(vol[at(x + 1, y, z)]) && wall(vol[at(x - 1, y, z)]) && vol[at(x, y, z + 1)] == 0 && vol[at(x, y, z - 1)] == 0;
        let in_z = wall(vol[at(x, y, z + 1)]) && wall(vol[at(x, y, z - 1)]) && vol[at(x + 1, y, z)] == 0 && vol[at(x - 1, y, z)] == 0;
        if up && (in_x || in_z) { let nb = vol[at(x + if in_x { 1 } else { 0 }, y, z + if in_z { 1 } else { 0 })]; *holes.entry(BLOCKS[nb as usize].name.to_string()).or_default() += 1; if list.len() < 30 { list.push([x as i32 - r, y as i32, z as i32 - r]); } } } } }
    println!("trous dans les murs : {}", holes.values().sum::<usize>()); for (k, v) in &holes { println!("  dans {k} : {v}"); } println!("  exemples : {:?}", list);
}
