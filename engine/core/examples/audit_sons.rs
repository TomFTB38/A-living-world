//! Inventaire sonore : chaque bloc, sa base (sans sens ni forme ni essence), sa matière de texture, sa catégorie, sa
//! dureté, le son qu'il a aujourd'hui, son nom en jeu. Sortie : TSV.
fn main() {
    use alw_core::blocks::{BLOCKS, MATERIALS, VARIANTS};
    let cle = |m: &alw_core::audio::Mat| format!("{:?}{:?}{:?}", m.step, m.hit, m.brk);
    let d = alw_core::data::db();
    println!("id\tnom\tbase\tforme\tessence\tmatiere\tcat\tdurete\tsolide\tlumiere\tmodele\tson_actuel\tlibelle");
    for b in BLOCKS.iter() { if b.name == "air" { continue; }
        let m = alw_core::audio::sound_of(b.name); let c = cle(m);
        let son = alw_core::audio::SOUNDS.iter().find(|s| cle(&s.1) == c).map_or(format!("({})", m.m), |s| s.0.to_string());
        let (w, sans) = alw_core::bois::sans(b.name); let sans = sans.split('@').next().unwrap_or(sans);
        // une dalle, une marche, une pente… sonne comme sa matière ; une porte, une trappe, un volet restent eux-mêmes
        let (forme, base) = match alw_core::shapes::info(b.id) { Some(i) if i.kind != alw_core::shapes::Kind::Turn => { let mat = alw_core::shapes::material(b.id); let mn = alw_core::bois::sans(BLOCKS[mat as usize].name).1;
            (format!("{:?}", i.kind), if mat != b.id && sans.starts_with(mn) { mn.to_string() } else { alw_core::bois::sans(BLOCKS[i.base as usize].name).1.to_string() }) }, _ => (String::new(), sans.to_string()) };
        let tex = MATERIALS.get(b.faces[0] as usize / VARIANTS as usize).copied().unwrap_or("");
        let lib = d.get(b.name).or_else(|| b.drop.and_then(|x| d.get(x))).map_or("", |i| i.label);
        println!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", b.id, b.name, base, forme, alw_core::bois::BOIS[w].nom, if b.model.is_some() { "" } else { tex }, b.cat, b.hardness, b.solid, b.light, b.model.unwrap_or(""), son, lib);
    }
}
