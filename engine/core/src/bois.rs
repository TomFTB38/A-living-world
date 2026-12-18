//! Les essences de bois. Chaque arbre donne ses planches ; ce qu'on bâtit et ce qu'on meuble en planches existe dans
//! chaque bois. Les blocs d'une essence portent son nom devant celui du bloc de chêne (« birch_door_200 »,
//! « acacia_chest@2 ») ; les formes de planches (dalles, marches, pentes, pièces fines) partent des planches de
//! l'essence (« birch_planks_slab ») et prennent sa matière d'elles-mêmes.
//!
//! Les modèles (porte, trappe, clôture, coffre, chaise…) sont dessinés une seule fois, en chêne. Pour une autre essence,
//! le mailleur repeint ce qu'il vient de dessiner (`repeindre`) : le bois prend la texture et la couleur de l'essence, à
//! la même clarté (un cadre sombre reste sombre, une planche claire reste claire) ; le fer, l'étoffe, la pierre ne
//! changent pas.
use crate::blocks::{by_name, Id, BLOCKS, MATERIALS, VARIANTS};
use std::sync::OnceLock;

/// Une essence : le préfixe de ses blocs, son nom, ses planches (bloc et objet), la matière de leur texture, ses rondins.
pub struct Bois { pub cle: &'static str, pub nom: &'static str, pub planches: &'static str, pub matiere: &'static str, pub rondin: &'static str }
/// Le chêne d'abord : ses blocs sont ceux d'origine, sans préfixe.
pub const BOIS: [Bois; 7] = [
    Bois { cle: "", nom: "chêne", planches: "planks", matiere: "planks", rondin: "oak_log" },
    Bois { cle: "birch", nom: "bouleau", planches: "birch_planks", matiere: "planks_birch", rondin: "birch_log" },
    Bois { cle: "spruce", nom: "épicéa", planches: "spruce_planks", matiere: "planks_spruce", rondin: "spruce_log" },
    Bois { cle: "beech", nom: "hêtre", planches: "beech_planks", matiere: "planks_beech", rondin: "beech_log" },
    Bois { cle: "acacia", nom: "acacia", planches: "acacia_planks", matiere: "planks_acacia", rondin: "acacia_log" },
    Bois { cle: "palm", nom: "palmier", planches: "palm_planks", matiere: "planks_palm", rondin: "palm_log" },
    Bois { cle: "dead", nom: "bois mort", planches: "dead_planks", matiere: "planks_dead", rondin: "dead_log" },
];
/// Les objets de chêne qui existent dans chaque essence (leur nom de bloc de base).
pub const MODELES: [&str; 21] = ["door", "trapdoor", "shutter", "fence", "garden_gate", "picket_fence", "balustrade_wood", "chest", "chair", "bench", "armchair", "stool", "table", "round_table", "cupboard", "wardrobe", "dresser", "writing_desk", "wine_rack", "shelf", "sawhorse"];
/// Les formes taillées dans les planches.
pub const FORMES: [&str; 16] = ["_slab", "_stairs", "_vslab", "_slope", "_corner", "_valley", "_ridge", "_peak", "_sill", "_cladding", "_moulding", "_fillet", "_pilaster", "_quoin", "_nub", "_column"];

/// Le nom d'un bloc ou d'un objet de chêne dans l'essence `w` (son nom propre pour le chêne) : « door » → « birch_door »,
/// « planks_slab » → « birch_planks_slab », « planks » → « birch_planks ».
pub fn nom_en(base: &str, w: usize) -> String {
    if w == 0 { return base.to_string(); } let b = &BOIS[w];
    if let Some(r) = base.strip_prefix("planks") { if r.is_empty() || FORMES.iter().any(|f| r.starts_with(f)) { return format!("{}{r}", b.planches); } }
    format!("{}_{base}", b.cle)
}
/// Le nom sans l'essence (« birch_chair@2 » → « chair@2 », « birch_planks_slab » → « planks_slab »), et l'essence.
pub fn sans(name: &str) -> (usize, &str) {
    for (w, b) in BOIS.iter().enumerate().skip(1) {
        if let Some(r) = name.strip_prefix(b.cle).and_then(|r| r.strip_prefix('_')) {
            let stem = r.split('@').next().unwrap_or(r);
            if MODELES.iter().any(|m| stem == *m || (stem.starts_with(m) && famille(m, stem))) { return (w, r); }
        }
        if let Some(r) = name.strip_prefix(b.planches) { if r.is_empty() || FORMES.iter().any(|f| r.starts_with(f)) { return (w, &name[b.planches.len() - "planks".len()..]); } }
    }
    (0, name)
}
/// « door_200 » est bien une porte, « trapdoor_open_1 » une trappe : le suffixe appartient à la famille.
fn famille(m: &str, stem: &str) -> bool {
    let r = &stem[m.len()..];
    match m { "door" => r.len() == 4 && r[1..].bytes().all(|c| c.is_ascii_digit()), "trapdoor" | "shutter" => matches!(r, "_1" | "_2" | "_3" | "_open" | "_open_1" | "_open_2" | "_open_3"), "chest" => r == "_open", _ => false }
}
/// L'essence d'un bloc (0 : chêne ou sans essence).
pub fn de(id: Id) -> usize {
    static T: OnceLock<Vec<u8>> = OnceLock::new();
    T.get_or_init(|| BLOCKS.iter().map(|b| sans(b.name).0 as u8).collect())[id as usize] as usize
}
/// Le bloc de chêne qui correspond (le même état) : ce que le jeu sait déjà dessiner et faire fonctionner.
pub fn chene(id: Id) -> Id { if de(id) == 0 { return id; } by_name(sans(BLOCKS[id as usize].name).1).unwrap_or(id) }
/// Le même bloc dans une autre essence (le même état), s'il existe.
pub fn en(id: Id, w: usize) -> Option<Id> { let (_, s) = sans(BLOCKS[id as usize].name); by_name(&nom_en(s, w)) }

fn couche(m: &str) -> Option<usize> { MATERIALS.iter().position(|x| *x == m).map(|i| i * VARIANTS as usize) }
/// Les matières de bois qu'on repeint (leurs quatre variantes de texture).
fn de_bois(layer: usize) -> bool {
    static L: OnceLock<Vec<usize>> = OnceLock::new();
    let l = L.get_or_init(|| ["planks", "wood_inner", "dark_timber", "planks_birch", "planks_spruce", "boards"].iter().filter_map(|m| couche(m)).collect());
    l.iter().any(|b| layer >= *b && layer < *b + VARIANTS as usize)
}
/// Repeint les sommets `[de, a)` d'un tampon dans l'essence `w` : le bois texturé prend la texture de l'essence ; le
/// bois uni (les petites pièces de couleur brune) prend sa couleur ; chacun garde sa clarté.
pub fn repeindre(o: &mut crate::mesher::VBuf, de: usize, a: usize, w: usize) {
    if w == 0 || a <= de { return; }
    let Some(cible) = couche(BOIS[w].matiere) else { return }; let moy = crate::mesher::mat_avg2();
    // la clarté se garde relativement au chêne : un cadre plus sombre que la planche de chêne le reste dans l'essence,
    // mais le bouleau reste plus clair que le chêne, le bois mort plus gris
    let teinte = moy[cible]; let lum = |c: [f64; 3]| 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2];
    let chene = couche("planks").map_or(0.2, |c| lum(moy[c])).max(1e-3);
    for v in de..a {
        let q = &mut o.data[v * crate::mesher::VSIZE..(v + 1) * crate::mesher::VSIZE];
        let layer = i16::from_le_bytes([q[6], q[7]]) as usize; let kind = q[15]; let t = [q[16], q[17], q[18]].map(|x| x as f64 / 127.5);
        if kind == crate::mesher::kind::TEX && de_bois(layer) {
            // la couleur rendue : texture × teinte ; on garde sa clarté, on prend la couleur de l'essence
            let avant = moy[layer - layer % VARIANTS as usize]; let c = [avant[0] * t[0], avant[1] * t[1], avant[2] * t[2]]; let k = (lum(c) / chene).clamp(0.0, 1.99);
            let nl = (cible + layer % VARIANTS as usize) as i16; q[6..8].copy_from_slice(&nl.to_le_bytes()); for i in 0..3 { q[16 + i] = (k * 127.5).round().clamp(0.0, 255.0) as u8; }
        } else if kind == crate::mesher::kind::FLAT {
            // une pièce unie : brune (le rouge l'emporte sur le vert, le vert sur le bleu, assez saturée) → la couleur de l'essence
            let (hi, lo) = (t[0].max(t[1]).max(t[2]), t[0].min(t[1]).min(t[2])); let sat = if hi > 0.0 { (hi - lo) / hi } else { 0.0 };
            if t[0] >= t[1] && t[1] >= t[2] * 0.95 && sat > 0.22 && sat < 0.85 && hi < 1.02 {
                let k = lum(t.map(|x| x * x)) / chene; // affichée : la valeur au carré
                for i in 0..3 { q[16 + i] = ((teinte[i] * k).sqrt().clamp(0.0, 1.99) * 127.5).round() as u8; }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::by_name;
    #[test]
    fn les_noms_des_essences() {
        assert_eq!(sans("birch_door_210"), (1, "door_210")); assert_eq!(sans("acacia_chest_open@2"), (4, "chest_open@2")); assert_eq!(sans("dead_planks_slab_top"), (6, "planks_slab_top"));
        assert_eq!(sans("dead_log"), (0, "dead_log")); assert_eq!(sans("birch_planks"), (1, "planks")); assert_eq!(sans("spruce_trapdoor_open_3"), (2, "trapdoor_open_3")); assert_eq!(sans("palm_chair@1"), (5, "chair@1"));
        assert_eq!(nom_en("planks_stairs_top_2", 3), "beech_planks_stairs_top_2"); assert_eq!(nom_en("door_301", 2), "spruce_door_301"); assert_eq!(nom_en("chest", 0), "chest");
        // chaque modèle existe dans chaque essence, et redevient le chêne
        for w in 1..BOIS.len() { for m in MODELES { let id = by_name(&nom_en(m, w)).unwrap_or_else(|| panic!("{} manque", nom_en(m, w))); assert_eq!(de(id), w); assert_eq!(BLOCKS[chene(id) as usize].name, m); } }
        // une porte de bouleau tourne et s'ouvre en restant de bouleau
        let d = by_name("birch_door").unwrap(); let v = crate::shapes::variant(d, 2, false, true, true); assert_eq!(BLOCKS[v as usize].name, "birch_door_211");
        let i = crate::shapes::info(v).unwrap(); assert!(i.open && i.upper && i.facing == 2 && i.base == d);
        let s = by_name("dead_planks_slab").unwrap(); assert_eq!(BLOCKS[crate::shapes::variant(s, 0, true, false, false) as usize].name, "dead_planks_slab_top");
        assert_eq!(BLOCKS[crate::shapes::material(by_name("acacia_planks_stairs_1").unwrap()) as usize].name, "acacia_planks");
        let c = by_name("acacia_chest@3").unwrap(); assert!(crate::blocks::is_chest_shut(c)); assert_eq!(BLOCKS[crate::blocks::chest_flip(c) as usize].name, "acacia_chest_open@3");
        let l = by_name("legendary_chest@1").unwrap(); assert!(crate::blocks::is_chest_shut(l) && crate::blocks::is_legendary_chest(l)); assert_eq!(BLOCKS[crate::blocks::chest_flip(l) as usize].name, "legendary_chest_open@1");
        assert_eq!(BLOCKS[crate::mobilier::turned(by_name("beech_chair").unwrap(), 2).unwrap() as usize].name, "beech_chair@2"); assert_eq!(crate::mobilier::seat(by_name("beech_chair@2").unwrap()), Some(0.52));
    }
}
