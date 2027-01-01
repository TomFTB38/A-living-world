//! Le poids de chaque pièce des modèles animés (en quads), de la plus lourde à la plus légère, et la limite du tampon.
fn main() { let m = alw_core::actors::Models::build(); let mut v: Vec<(&str, u32)> = m.parts.iter().map(|(k, r)| (*k, r.count / 6)).collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("total {} quads, {} octets (limite 268 435 456)", m.n / 4, m.data.len()); for (k, n) in &v { println!("{n:>8} {k}"); } }
