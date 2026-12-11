# Aethéria — reconstruction de la capitale

Cahier des charges : « Master prompt — reconstruction intégrale de la capitale d'Aethéria » (décembre 2026).

## Où sont les choses

| Quoi | Où |
|---|---|
| Planches de référence (74, telles que reçues, recompressées) | `docs/aetheria/references/` |
| Registre des 50 patrons (dimensions, planches, statut, décisions) | `docs/aetheria/registre.md` (généré) |
| Le code des patrons | `engine/core/src/aeth_capitale.rs` |
| La galerie (chaque patron bâti, dans ses variantes) | `aetheria::GALERIE`, loin au sud de la cité |
| Vérification d'un patron (dimensions, flottants, accès à pied) et vues | `engine/tools/patron.py` (données : `cargo run --example patron_donnees -- <k>`) |
| Tests | `engine/core/tests/capitale.rs` |
| Point de restauration avant la reconstruction | branche `restauration-avant-capitale-v2` (commit 55bdb23) |

## Décisions prises sans validation explicite (à confirmer)

Le créateur a répondu « C'est parti » sans trancher les points soulevés ; on a appliqué ces choix par défaut :

- **Numérotation** : le catalogue officiel des 50 patrons fait foi (§5 du cahier). Les planches qui portent un numéro
  déjà pris sont mises de côté et proposées comme variantes : « B22 — Moulin à grain » (variante de B47),
  « B41 — Centre stratégique » et « B42/B43 — Arsenal militaire » (variantes de B38 / B40), « B45 — Oratoire des
  Jardins » et « B46 — Cloître de méditation » (hors catalogue). Rien n'est ajouté sans validation.
- **Dimensions** : celles du catalogue, quand une planche en annonce d'autres (B31, B32, B33, B44).
- **Puits d'Éther (B49)** : le gouffre officiel (§34), pas la tour-fontaine de la planche.
- **Style** : les planches sont reproduites telles quelles (maisons méditerranéennes, commerces et ateliers à pans de
  bois) ; la cohérence d'ensemble viendra des quartiers.

## Phase 1 — bâtiments pilotes

B12 (petite maison), B14 (maison familiale), B22 (petite boutique), chacun en trois variantes (A, B, C).
Nouveaux blocs : tuiles bleues, violettes et vert d'eau (avec leurs pentes), volets peints (bleu, vert, rouge),
auvents violet, vert et vert d'eau, tapis violet.
