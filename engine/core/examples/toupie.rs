//! Diagnostic : des créatures qui tournent sur place, perchées dans les arbres ou coincées. La nuit, en plusieurs lieux,
//! on suit chaque créature : sur quoi elle se tient, combien elle tourne, combien elle avance.
use alw_core::{blocks::*, player::*, session::*, stream::Preset};
const DT: f64 = 1.0 / 30.0;
fn ready(s: &mut Session) { for _ in 0..8000 { let p = s.player.p; s.world.update(p[0], p[2]); let _ = s.sync(); if s.world.waiting() == 0 && s.world.loaded() > 0 { return; } std::thread::sleep(std::time::Duration::from_millis(3)); } }
fn main() { if std::env::var("JOUR").is_ok() { day(); return; }
    let seed = 20261104; let a: Vec<String> = std::env::args().collect(); let n: usize = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(6);
    let (mut tot, mut perch, mut spin, mut stuck) = (0, 0, 0, 0);
    for k in 0..n {
        let (x, z) = ((k as f64 * 397.0) % 1500.0 - 700.0, (k as f64 * 611.0) % 1300.0 - 600.0);
        let mut s = Session::new(seed, &Preset { radius: 3, lod1: 1.5, lod2: 2.5 }, 4, [x, 120.0, z]); ready(&mut s); s.set_creative(false);
        let g = (0..200).rev().find(|y| s.world.get(x.floor() as i32, *y, z.floor() as i32).is_some_and(|b| is_solid(b) && !is_leaf(b))).unwrap_or(70);
        s.player.p = [x, g as f64 + 1.0, z]; s.player.v = [0.0; 3]; s.hour = 23.0;
        // suivi : position et cap d'il y a 1 s, cumul de rotation et de déplacement par créature (par adresse dans la liste, prudemment par l'espèce)
        let mut hist: std::collections::HashMap<(usize, i64, i64), (f64, f64, f64, [f64; 3], f64)> = Default::default();
        let mut seen = 0; let mut snaps = 0;
        for step in 0..(90.0 / DT) as usize {
            s.vit = [100.0; 3]; s.player.p = [x, g as f64 + 1.0, z]; s.hour = 23.0; s.tick(DT, Input::default(), Actions::default());
            if std::env::var("TRACE").ok().and_then(|t| t.parse::<usize>().ok()) == Some(k) && (1500..1560).contains(&step) { for (i, f) in s.horde.foes.iter().enumerate() { if f.dead == 0.0 && (f.p[0] - x).hypot(f.p[2] - z) < 60.0 { println!("    {step} #{i} {} {:?} yaw {:.2} p {:.2} {:.2} {:.2} vit {:.2}", alw_core::hostile::bestiary().species[f.sp].id, f.state, f.yaw, f.p[0], f.p[1], f.p[2], f.speed); } } }
            for (i, f) in s.horde.foes.iter().enumerate() { if f.dead != 0.0 { continue; }
                let key = (i, f.sp as i64, 0); let e = hist.entry(key).or_insert((0.0, 0.0, f.yaw, f.p, 0.0));
                let mut dy = f.yaw - e.2; while dy > std::f64::consts::PI { dy -= std::f64::consts::TAU; } while dy < -std::f64::consts::PI { dy += std::f64::consts::TAU; }
                e.0 += dy.abs(); e.1 += (f.p[0] - e.3[0]).hypot(f.p[2] - e.3[2]); e.2 = f.yaw; e.3 = f.p; e.4 += DT; if dy.abs() > 0.5 { snaps += 1; } }
        }
        for (i, f) in s.horde.foes.iter().enumerate() { if f.dead != 0.0 { continue; } seen += 1; tot += 1;
            let under = s.world.get(f.p[0].floor() as i32, (f.p[1] - 0.5).floor() as i32, f.p[2].floor() as i32).unwrap_or(0); let b = &BLOCKS[under as usize];
            let h = hist.get(&(i, f.sp as i64, 0)).copied().unwrap_or_default(); let name = alw_core::hostile::bestiary().species[f.sp].id;
            let on_tree = is_leaf(under) || b.name.contains("_log") || b.name.ends_with("_branch"); /* un plancher de planches n'est pas un arbre */ let spinning = h.4 > 10.0 && h.0 / h.4 > 0.5 && h.1 / h.4 < 0.25; let stuck_ = h.4 > 20.0 && h.1 / h.4 < 0.05 && !matches!(f.state, alw_core::hostile::Ai::Repos);
            if on_tree { perch += 1; } if spinning { spin += 1; } if stuck_ { stuck += 1; }
            if on_tree || spinning || stuck_ { println!("  lieu {k} {name} {:?} sur {} ({}) : rot {:.2} rad/s, dépl {:.2} m/s, {:?}{}{}", [f.p[0] as i32, f.p[1] as i32, f.p[2] as i32], b.name, b.cat, h.0 / h.4.max(1.0), h.1 / h.4.max(1.0), f.state, if spinning { " TOUPIE" } else { "" }, if on_tree { " PERCHÉ" } else { "" }); }
        }
        println!("lieu {k} ({x:.0}, {z:.0}) : {seen} créatures, {snaps} virages brusques (>0,5 rad en une image)");
    }
    println!("TOTAL {tot} créatures : {perch} perchées, {spin} toupies, {stuck} immobiles hors repos");
}
// Le jour : les bêtes (renards, lièvres, loups, bêtes de ferme…) : perchées ? toupies ?
#[allow(dead_code)]
pub fn day() {
    let seed = 20261104; let (mut tot, mut perch, mut spin, mut snaps) = (0, 0, 0, 0);
    for k in 0..8usize {
        let (x, z) = ((k as f64 * 397.0) % 1500.0 - 700.0, (k as f64 * 611.0) % 1300.0 - 600.0);
        let mut s = Session::new(seed, &Preset { radius: 3, lod1: 1.5, lod2: 2.5 }, 4, [x, 120.0, z]); ready(&mut s); s.set_creative(false);
        let g = (0..200).rev().find(|y| s.world.get(x.floor() as i32, *y, z.floor() as i32).is_some_and(|b| is_solid(b) && !is_leaf(b))).unwrap_or(70);
        let mut hist: std::collections::HashMap<u32, (f64, f64, f64, [f64; 3], f64)> = Default::default();
        for _ in 0..(90.0 / DT) as usize {
            s.vit = [100.0; 3]; s.player.p = [x, g as f64 + 1.0, z]; s.hour = 12.0; s.tick(DT, Input::default(), Actions::default());
            for c in &s.wild.all { let e = hist.entry(c.farm.id).or_insert((0.0, 0.0, c.yaw, c.p, 0.0));
                let mut dy = c.yaw - e.2; while dy > std::f64::consts::PI { dy -= std::f64::consts::TAU; } while dy < -std::f64::consts::PI { dy += std::f64::consts::TAU; }
                e.0 += dy.abs(); e.1 += (c.p[0] - e.3[0]).hypot(c.p[2] - e.3[2]); e.2 = c.yaw; e.3 = c.p; e.4 += DT; if dy.abs() > 0.5 { snaps += 1; } }
        }
        for c in &s.wild.all { tot += 1; let under = s.world.get(c.p[0].floor() as i32, (c.p[1] - 0.5).floor() as i32, c.p[2].floor() as i32).unwrap_or(0); let b = &BLOCKS[under as usize];
            let h = hist.get(&c.farm.id).copied().unwrap_or_default(); let on_tree = is_leaf(under) || b.name.contains("_log") || b.name.ends_with("_branch");
            let spinning = h.4 > 10.0 && h.0 / h.4 > 0.5 && h.1 / h.4 < 0.25 && !matches!(c.kind, alw_core::wild::Kind::Fish | alw_core::wild::Kind::Reef | alw_core::wild::Kind::Crow | alw_core::wild::Kind::Gull | alw_core::wild::Kind::Bat | alw_core::wild::Kind::Glowbug | alw_core::wild::Kind::Tumble);
            if on_tree { perch += 1; } if spinning { spin += 1; }
            if on_tree || spinning { println!("  lieu {k} {:?} sur {} : rot {:.2} rad/s, dépl {:.2} m/s{}{}", c.kind, b.name, h.0 / h.4.max(1.0), h.1 / h.4.max(1.0), if spinning { " TOUPIE" } else { "" }, if on_tree { " PERCHÉ" } else { "" }); } }
        println!("jour, lieu {k} : {} bêtes", s.wild.all.len());
    }
    println!("JOUR : {tot} bêtes : {perch} perchées, {spin} toupies, {snaps} virages brusques");
}
