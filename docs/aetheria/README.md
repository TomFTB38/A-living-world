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
  moitié (leurs jardins restent). Puis les cœurs d'îlots : derrière les façades sur rue, de petites maisons et des ateliers
  se serrent autour de cours, chacun relié à la rue par un passage pavé (en pavés) que rien ne bouche ensuite ; partout
  sauf les quartiers royal, institutionnel et énergétique, et un îlot noble sur trois garde son jardin. Résultat :
  **1 814 bâtiments**, 35 % de la surface bâtie (le plan dit 40 % ; la surface comprend les avenues, les places, les
  terrasses et les remparts). Contrôle : `examples/acces_cadastre.rs` (chaque seuil relié aux rues).
- **Lieux des quêtes conservés** (anciens modèles, déplacés dans leur quartier) : l'hôtel du Conseil, l'hospice, la
  maison au toit-jardin (la résidence du héros), le puits d'Éther, le portail, les relais. Les édifices de quartier que
  cherche la guerre des factions portent leur ancien nom (`alias` du cadastre).
- **Ponts et territoires, comme le plan** : les quatre ponts restent droits, deux de chaque côté. Pont I à l'ouest vers
  les Terres corrompues, pont II à l'est vers la Forge des Titans (sur w = -90), pont III à l'est vers la Citadelle, pont
  IV à l'ouest vers le Sanctuaire interdit (sur w = -330, au nord-ouest). La Forge et le Sanctuaire ont été déplacés et
  tournés d'un quart de tour avec leur pont : ils restent décrits dans leur ancien repère (`LANDS_AVANT`, `TOUR`,
  `depuis_ancien` / `vers_ancien_f`) ; leur relief, leur forme, le grand volcan et le temple tournent avec eux.
- **Escaliers** : là où une rue ou une ruelle bute sur un mur de terrasse et reprend huit blocs plus bas, un escalier de
  marbre de toute sa largeur (523 départs de marche, soit une centaine d'escaliers ; `aetheria::escaliers`).
- **Souterrain** (§ 37, `cite::souterrain`) : un anneau de galeries autour du Puits (hors des Profondeurs), une branche
  sous chaque avenue et sous l'axe monumental, une salle de distribution à chaque départ, une réserve à chaque coude, une
  crypte sous le quartier sacré, une salle technique sous chaque station d'Éther (B50) reliée au réseau ; treize
  édicules d'accès (un escalier en colimaçon chacun) ; trois passages secrets (la crypte, deux réserves : un mur
  fissuré à casser, un boyau, une cache voûtée et son coffre ; `aetheria::secrets`).
- **Habitations achetables** (§ 44) : dix-huit (trois par catégorie : petite maison B12, maison de citoyen B13, familiale
  B14, avec terrasse B16, résidence panoramique B20, villa aristocratique B09), un poteau « À vendre » devant chacune ;
  clic droit : le prix, puis l'achat. Dans la capitale, on ne casse ni ne pose rien dans un bâtiment qui n'est pas à soi
  (hors mode créatif) ; une habitation achetée s'aménage librement.
- **Habitants** : la foule des voies suit les avenues du plan ; chaque quartier a ses gens ; dans chaque commerce,
  atelier, caserne, temple, laboratoire, institution, quelqu'un à son poste derrière la porte ; une maison sur trois a
  un habitant qui en sort et flâne. Le soir, chacun rentre à pied chez lui (la maison du plan la plus proche), y va
  de pièce en pièce et d'étage en étage, s'assoit, se couche et dort ; le matin il ressort. Les 100 habitants les plus
  proches du joueur sont simulés en entier, les autres avancent sans consulter les blocs (`aeth_pnj::tick_pres`).
- **Flancs** : les murs latéraux et arrière des patrons reçoivent des fenêtres aux hauteurs de celles de la façade, là
  où une pièce est derrière.
- **Le dessous de l'île** (`dessous_capitale`, `roche_dessous`) : une coque au rebord découpé, neuf grandes pointes (la
  plus longue à 330 blocs sous la surface) et une forêt de pointes moyennes et petites ; de la terre sous la surface, puis
  de la roche en strates ondulées (pierre, ardoise, granit, roche des abysses), de la mousse par plaques, et par endroits
  des veines d'Éther qui luisent (nouveau bloc : `aether_vein`, la roche veinée d'Éther). Profil : `cargo run --release
  --example vue_dessous`.
- **Amas de roche** : de loin en loin au bord de l'île (une cinquantaine), deux ou trois boules de roche à cheval sur le
  bord de la falaise, jamais devant un pont, la place d'arrivée ni une cascade. Le dessous reste au moins jusqu'à y = 8
  passé le bord, pour que les galeries restent dans la roche (vérifié par le test des galeries).
- **Murs nus** : sur les flancs et l'arrière, là où il n'y a pas de fenêtre, un soubassement d'une autre pierre au pied
  et, une case sur quatre, une chaîne verticale (marbre veiné sur le marbre, bois sombre sur les commerces et ateliers) ;
  du lierre quand le mur est en retrait dans l'emprise.
- **Les heures des habitants** : chaque flâneur a sa maison (la plus proche du plan, ou celle d'où il est sorti) ; le soir
  (de 21 h à 23 h, peu à peu) il y rentre à pied, de case en case vers sa porte, et le matin (de 5 h à 7 h) il en ressort par
  sa porte ; au cœur de la nuit, qui n'a pas été vu rentrer est déjà chez lui. Les autres passants s'effacent ; les gardes veillent ;
  personne à son poste dans les boutiques, ateliers et bureaux avant 8 h ni après 20 h (test :
  `les_habitants_vivent_au_rythme_des_heures`).
