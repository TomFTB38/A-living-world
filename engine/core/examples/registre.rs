//! Le registre des 50 patrons de la capitale (aeth_capitale.rs), en Markdown : `registre > docs/aetheria/registre.md`.
use alw_core::aeth_patrons::capitale::{Statut, REGISTRE};
fn main() {
    println!("# Aethéria — registre des 50 patrons\n\nGénéré par `cargo run --example registre` depuis `engine/core/src/aeth_capitale.rs` (ne pas modifier à la main).\nLes planches sont dans `references/` (le nom du fichier est celui de la planche reçue). Dimensions : largeur × profondeur × hauteur, en blocs.\n");
    println!("| ID | Bâtiment | Quartier | Dimensions | Planches | Statut | Décisions et écarts |\n|---|---|---|---|---|---|---|");
    for p in REGISTRE.iter() { let st = match p.statut { Statut::AFaire => "À faire", Statut::EnCours => "En cours", Statut::ACorriger => "À corriger", Statut::Bloque => "Bloqué", Statut::Valide => "Validé" };
        let pl: Vec<String> = p.planches.iter().map(|x| format!("[{x}](references/{x}.jpg)")).collect();
        println!("| {} | {} | {} | {} × {} × {} | {} | {} | {} |", p.id, p.nom, p.quartier, p.dims.0, p.dims.1, p.dims.2, pl.join(" "), st, p.notes); }
}
