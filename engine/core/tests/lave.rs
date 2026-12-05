//! La lave est un liquide : elle tombe, s'étale lentement et peu loin, se vide sans source, et se fige au contact de l'eau.
use alw_core::{blocks::*, flow::*, player::Voxels};
use std::collections::HashMap;
struct W(HashMap<(i32, i32, i32), u16>);
impl Voxels for W { fn get(&self, x: i32, y: i32, z: i32) -> Option<u16> { if y < 10 { return Some(B::STONE); } Some(*self.0.get(&(x, y, z)).unwrap_or(&0)) } }
fn run(w: &mut W, f: &mut Flow, secs: f64) { let n = (secs / 0.1) as usize; for _ in 0..n { for (x, y, z, b) in f.step(0.1, &*w) { if b == 0 { w.0.remove(&(x, y, z)); } else { w.0.insert((x, y, z), b); } } } }
fn lvl(w: &W, p: (i32, i32, i32)) -> Option<u8> { w.0.get(&p).copied().filter(|b| is_lava(*b)).map(lava_level) }
#[test]
fn la_lave_coule_lentement_et_peu_loin() {
    let mut w = W(HashMap::new()); w.0.insert((0, 14, 0), B::LAVA); let mut f = Flow::default(); f.touch(0, 14, 0);
    run(&mut w, &mut f, 2.0); assert!(lvl(&w, (0, 10, 0)).is_none(), "en deux secondes elle n'a pas encore atteint le sol");
    run(&mut w, &mut f, 60.0); assert!(!f.busy(), "elle se stabilise");
    assert_eq!(lvl(&w, (0, 13, 0)), Some(7), "elle tombe"); assert_eq!(lvl(&w, (0, 10, 0)), Some(7));
    assert_eq!(lvl(&w, (1, 14, 0)), Some(6), "la source alimente ses côtés, qui tombent aussi"); assert_eq!(lvl(&w, (1, 10, 0)), Some(7));
    assert_eq!(lvl(&w, (2, 10, 0)), Some(5), "au sol elle s'étale en perdant deux niveaux par case"); assert_eq!(lvl(&w, (4, 10, 0)), Some(1));
    assert!(lvl(&w, (5, 10, 0)).is_none(), "et s'arrête trois cases plus loin");
    w.0.remove(&(0, 14, 0)); f.touch(0, 14, 0); run(&mut w, &mut f, 120.0); assert!(w.0.is_empty(), "sans source tout se vide : {}", w.0.len());
}
#[test]
fn la_lave_se_fige_au_contact_de_l_eau() {
    let mut w = W(HashMap::new()); w.0.insert((0, 10, 0), B::LAVA); w.0.insert((3, 10, 0), B::WATER); let mut f = Flow::default(); f.touch(0, 10, 0); f.touch(3, 10, 0);
    run(&mut w, &mut f, 30.0);
    let stone = (0..6).filter(|x| w.0.get(&(*x, 10, 0)) == Some(&B::COBBLESTONE) || w.0.get(&(*x, 10, 0)) == Some(&B::OBSIDIAN)).count();
    assert!(stone > 0, "là où la lave rencontre l'eau, la roche se forme : {:?}", (0..6).map(|x| w.0.get(&(x, 10, 0)).map(|b| BLOCKS[*b as usize].name)).collect::<Vec<_>>());
}
