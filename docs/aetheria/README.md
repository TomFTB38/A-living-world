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
| L'île (terrain, quartiers, voies) | `engine/core/src/aetheria.rs` (`capital_top`, `QUARTIERS`, `VOIES`, `street`) |
| Le plan cadastral (le millier de bâtiments) | `engine/core/src/aetheria/cite.rs` ; registre : `docs/aetheria/cadastre.csv`, vue : `plan_ile.png` (`cargo run --release --example plan_ile -- csv`) |
| Point de restauration avant l'île | branche `restauration-avant-ile` |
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

## Phase 3 — l'île (plan directeur V2.1)

- **Taille** : une île d'environ 1 200 × 1 000 blocs (contour irrégulier). Le palais au nord, le Puits d'Éther au centre,
  au fond d'un gouffre (sa place à la terrasse basse, trois gradins jusqu'à la ville haute), le Portail des Mondes au sud.
- **Niveaux** : chaque quartier tire le sol vers sa terrasse (L0 arrivée, L1 résidentiel et agricole, L2 commerces,
  artisanat, culture, L3 institutions, sciences, militaire, énergie, L4 aristocratique et sacré, L5 palais) ; les murs de
  terrasse sont arrondis à huit blocs ; les avenues les franchissent en rampe douce (un demi-bloc par pas au plus).
- **Voies** : l'axe monumental (Portail → Puits → parvis du palais, avec ses canaux), sept avenues qui rayonnent du Puits
  vers les ponts et les quartiers, deux anneaux ; une trame de rues et de ruelles dont des tronçons manquent (de grands
  îlots chez les grands édifices, des impasses).
- **Bâtiments** : décision du créateur (déc. 2026) : « île 1 200 × 1 000, environ 1 000 bâtiments ». La répartition du
  plan (§ 14, 300 bâtiments) est multipliée par 3,4 (les monuments uniques restent seuls : tribunal, observatoire, grand
  temple, bibliothèque, théâtre) ; les quartiers populaires comblent ensuite leurs façades libres, les quartiers nobles à
  moitié (leurs jardins restent). Résultat : **1 392 bâtiments**, 28 % de la surface bâtie (le plan dit 40 %).
- **Lieux des quêtes conservés** (anciens modèles, déplacés dans leur quartier) : l'hôtel du Conseil, l'hospice, la
  maison au toit-jardin (la résidence du héros), le puits d'Éther, le portail, les relais. Les édifices de quartier que
  cherche la guerre des factions portent leur ancien nom (`alias` du cadastre).
- **Écarts au plan, à confirmer** : les ponts restent droits et suivent les axes (un pont tourné aurait obligé à
  rebâtir les territoires) : pont I à l'ouest (comme le plan), pont II au nord-est (le plan : à l'est), pont III à l'est
  (comme le plan), pont IV au sud-ouest (le plan : au nord-ouest). Les territoires sont décalés en bloc (le Sanctuaire
  interdit est bâti dans son ancien repère, décalé).
- **Pas encore fait** : des escaliers là où une rue bute sur un mur de terrasse (on passe par les avenues), le réseau
  souterrain (§ 37), les logements achetables, l'occupation des bâtiments par les PNJ.
