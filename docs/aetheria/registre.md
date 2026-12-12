# Aethéria — registre des 50 patrons

Généré par `cargo run --example registre` depuis `engine/core/src/aeth_capitale.rs` (ne pas modifier à la main).
Les planches sont dans `references/` (le nom du fichier est celui de la planche reçue). Dimensions : largeur × profondeur × hauteur, en blocs.

| ID | Bâtiment | Quartier | Dimensions | Planches | Statut | Décisions et écarts |
|---|---|---|---|---|---|---|
| B01 | Palais de l'Éternité | royal | 95 × 75 × 65 | [d6a5498e](references/d6a5498e.jpg) [067c7394](references/067c7394.jpg) | Validé | Déjà construit (aeth_palais.rs) ; conservé tel quel. |
| B02 | Pavillon royal | royal | 23 × 19 × 15 | [ecd50368](references/ecd50368.jpg) | À faire |  |
| B03 | Résidence des hauts dignitaires | royal | 29 × 23 × 22 | [a43743bc](references/a43743bc.jpg) | À faire |  |
| B04 | Hôtel du Conseil | institutionnel | 39 × 29 × 26 | [47401c17](references/47401c17.jpg) [71e29938](references/71e29938.jpg) | À faire | Deux planches : 4 niveaux (RDC + 2 étages + dôme) ou RDC + 3 étages ; on suit la première. |
| B05 | Administration centrale | institutionnel | 25 × 21 × 18 | [702de0a3](references/702de0a3.jpg) [71e29938](references/71e29938.jpg) | À faire | Volume annoncé 9 450 ou 13 450 : sans effet (les dimensions font foi). |
| B06 | Tribunal d'Aethéria | institutionnel | 31 × 25 × 24 | [8fade464](references/8fade464.jpg) [02d8ec35](references/02d8ec35.jpg) | À faire |  |
| B07 | Siège de faction | institutionnel | 35 × 29 × 30 | [8fade464](references/8fade464.jpg) [02d8ec35](references/02d8ec35.jpg) | À faire | Les cinq variantes de faction des planches (impériale, maritime…) seront celles des cinq factions du jeu. |
| B08 | Maison de notable | aristocratique | 19 × 15 × 16 | [6490b0b3](references/6490b0b3.jpg) [07421016](references/07421016.jpg) | À faire | 07421016 : planche sans légende, 19 × 15 × 16, rattachée ici. |
| B09 | Villa aristocratique | aristocratique | 25 × 21 × 20 | [eccd0581](references/eccd0581.jpg) [7d262d32](references/7d262d32.jpg) | À faire | 7d262d32 : villa à tour et dôme sans légende, rattachée ici. |
| B10 | Villa à cour intérieure | aristocratique | 29 × 25 × 18 | [6050db86](references/6050db86.jpg) [c7dd83f9](references/c7dd83f9.jpg) | À faire | c7dd83f9 : planche sans légende, 29 × 25 × 18. |
| B11 | Villa suspendue | aristocratique | 27 × 21 × 24 | [0fdbcc03](references/0fdbcc03.jpg) [71e29938](references/71e29938.jpg) | À faire |  |
| B12 | Petite maison | résidentiel | 7 × 9 × 6 | [277a13bd](references/277a13bd.jpg) | En cours | Pilote. H = 6 : couches 0 (soubassement) à 6 (parapet), comme la coupe A-A de la planche. Le rang w = 8 est le perron (marche, jardinières). |
| B13 | Maison de citoyen | résidentiel | 9 × 11 × 9 | [579ce98c](references/579ce98c.jpg) | En cours | RDC couches 1 à 3, plancher 4, étage 5 à 7 en retrait de deux rangs à l'ouest (la terrasse et sa pergola), toit-terrasse 8, parapet 9 ; l'escalier extérieur monte de la terrasse au toit. La pergola du toit de la planche ne tient pas sous H = 9 : elle passe sur la terrasse ouest. |
| B14 | Maison familiale | résidentiel | 13 × 11 × 12 | [0d34cb64](references/0d34cb64.jpg) | En cours | Pilote. Étage 1 : couches 1 à 4 ; plancher 5 ; étage 2 : 6 à 9 ; toit-terrasse 10 ; parapet 11 ; angles et pergola basse 12 (la planche place le toit à 11-12 : on garde la hauteur totale). Le rang w = 10 est le perron. |
| B15 | Maison mitoyenne | résidentiel | 7 × 13 × 12 | [18426af1](references/18426af1.jpg) [987b0b90](references/987b0b90.jpg) [7ca956b0](references/7ca956b0.jpg) [c4666177](references/c4666177.jpg) | En cours | Hauteurs d'étages différentes selon les planches : on suit le catalogue. Niveaux 1-3, 5-7, 9-11 ; au 2e étage, la terrasse est sur rue (w 8 à 10) sous la pergola (poutres en 12) et la chambre au fond : le toit-terrasse de la planche (h = 12) ne laisse pas de place à un parapet. |
| B16 | Maison avec terrasse | résidentiel | 11 × 11 × 12 | [95c1409d](references/95c1409d.jpg) [026e1dd0](references/026e1dd0.jpg) [c4666177](references/c4666177.jpg) | En cours | RDC couches 1 à 4, plancher 5, étage 6 à 9, toit-terrasse 10, parapet 11, pergola 12 (coupe A-A). Le logis occupe u 0 à 9 ; le rang u = 10 porte l'escalier extérieur, plein, du perron au toit. |
| B17 | Maison commerçante | résidentiel | 11 × 13 × 13 | [9c8fcb0c](references/9c8fcb0c.jpg) [39b7bcff](references/39b7bcff.jpg) [c4666177](references/c4666177.jpg) | En cours | RDC couches 1 à 4 (boutique, réserve), étages 6 à 8 et 10 à 12 ; au 2e étage la terrasse sur rue sous la pergola (poutres en 13), la chambre au fond. On suit les trois niveaux de la planche 9c8fcb0c. |
| B18 | Maison à cour intérieure | résidentiel | 15 × 15 × 12 | [3a3aa378](references/3a3aa378.jpg) [a3cf2096](references/a3cf2096.jpg) | En cours | RDC 1 à 4, étage 6 à 9, toit-terrasse 10, parapets 11 en créneaux, pergolas 12 : le RDC de la planche (h 0 à 6) est ramené à 4 pour tenir H = 12. Cour 5 × 5 au centre, colonnade à arcs ; échelle vers le toit. |
| B19 | Immeuble collectif | résidentiel | 17 × 15 × 23 | [a4a81ba0](references/a4a81ba0.jpg) | En cours | RDC 1 à 4, quatre étages de 3 (la planche en dessine cinq : à 3 de haut, ils ne tiennent pas sous H = 23 avec le comble), corniche 21, comble à la Mansart 22-23 ; les mitrons des cheminées dépassent en 24. |
| B20 | Maison de falaise | résidentiel | 11 × 9 × 14 | [fc86e31a](references/fc86e31a.jpg) | En cours | La roche monte à 14 dans l'angle nord-ouest ; la maison est au niveau du perron (la planche la surélève sur un grand escalier, qui sortirait de l'emprise). |
| B21 | Maison d'artisan | résidentiel | 13 × 11 × 12 | [a86213cb](references/a86213cb.jpg) | En cours | Variantes de la planche : A traditionnelle, B urbaine (enduit clair), C rurale (pierre brute, tuiles moussues). |
| B22 | Petite boutique | commercial | 9 × 9 × 7 | [84740556](references/84740556.jpg) [d6667c90](references/d6667c90.jpg) | En cours | Pilote. La planche « B22 — Moulin à grain » (27fcd006) contredit le catalogue : mise de côté, proposée comme variante de B47. Le rang w = 8 est le perron sous l'auvent ; la souche de cheminée dépasse d'une couche (v = 7). |
| B23 | Boutique spécialisée | commercial | 13 × 11 × 10 | [84740556](references/84740556.jpg) [d6667c90](references/d6667c90.jpg) | En cours | Un niveau sous haut plafond (murs 1 à 6, toit 7 à 10), pignon central sur rue. Variantes de la planche : artisanat (A), alchimie (B), bijouterie (C). |
| B24 | Grande boutique | commercial | 17 × 13 × 12 | [84740556](references/84740556.jpg) [d6667c90](references/d6667c90.jpg) | En cours | Mezzanine en U (plancher 5) autour d'un atrium, toit 9 à 12 et trois pignons sur rue. Variantes : grand bazar (A), maison des métiers (B), galerie marchande (C). |
| B25 | Taverne | commercial | 17 × 15 × 12 | [2d113487](references/2d113487.jpg) | En cours | RDC 1 à 4, étage 6-7 sous les pentes (toit 8 à 12) : le RDC de la planche (niveaux 1 à 6) est ramené à 4 pour loger l'étage sous H = 12. Les cloisons de l'étage montent jusqu'au toit. |
| B26 | Auberge | commercial | 21 × 17 × 17 | [a1a69c8e](references/a1a69c8e.jpg) | En cours | RDC 1 à 6, plancher 7, étage 8 à 12, toit 13 à 17, trois pignons sur rue (coupes de la planche). |
| B27 | Halle marchande | commercial | 29 × 23 × 15 | [ee7f5a38](references/ee7f5a38.jpg) | En cours | Voûte en berceau aplatie (12 à 15) avec verrière nervurée ; tours d'angle de 3 × 3. Le dessus des toiles d'étal et des entraits compte comme « case non atteinte » pour l'outil de contrôle : ce ne sont pas des sols. |
| B28 | Entrepôt commercial | commercial | 19 × 15 × 12 | [4cbf9fa6](references/4cbf9fa6.jpg) | En cours | Le pignon (faîte selon w) donne sur la rue, comme sur la planche : le magasin occupe u 3 à 15, la cour et la grue à l'ouest, le quai couvert à l'est. |
| B29 | Forge | artisanal | 15 × 13 × 11 | [bed2cd26](references/bed2cd26.jpg) | À faire |  |
| B30 | Atelier artisanal | artisanal | 11 × 13 × 9 | [6237b15f](references/6237b15f.jpg) | À faire |  |
| B31 | Atelier de précision | artisanal | 13 × 11 × 10 | [a7014e93](references/a7014e93.jpg) [d90e5825](references/d90e5825.jpg) | À faire | a7014e93 annonce 13 × 11 × 11 : on suit le catalogue (10). |
| B32 | Manufacture | artisanal | 23 × 19 × 15 | [925501b8](references/925501b8.jpg) [d90e5825](references/d90e5825.jpg) | À faire | 925501b8 annonce 25 × 17 × 16 : on suit le catalogue. |
| B33 | Atelier d'automates | artisanal | 19 × 17 × 14 | [443fef0b](references/443fef0b.jpg) [d90e5825](references/d90e5825.jpg) | À faire | 443fef0b annonce 17 × 15 × 14 : on suit le catalogue. |
| B34 | Laboratoire d'Éther | scientifique | 21 × 17 × 18 | [8fade464](references/8fade464.jpg) [02d8ec35](references/02d8ec35.jpg) | À faire |  |
| B35 | Académie scientifique | scientifique | 35 × 27 × 24 | [f0bf690a](references/f0bf690a.jpg) | À faire |  |
| B36 | Observatoire des Mondes oubliés | scientifique | 49 × 39 × 35 | [b939b51b](references/b939b51b.jpg) | À faire | Les six portails gardent les noms du cahier (Astérion, Aetherion, Léviathan, Gaïaron, Nyx, Basilic) et l'aspect de la planche. |
| B37 | Centre médical | scientifique | 23 × 19 × 16 | [aa2ffdb0](references/aa2ffdb0.jpg) | À faire |  |
| B38 | Caserne | militaire | 29 × 23 × 20 | [a7734a43](references/a7734a43.jpg) | À faire | « B41 — Centre stratégique » (fea54da2) et « Arsenal militaire » (2fb60078, c03e7784) : hors catalogue, proposés comme variantes de B38 et B40. |
| B39 | Poste de garde | militaire | 11 × 11 × 12 | [6a145b12](references/6a145b12.jpg) | À faire |  |
| B40 | Bastion militaire | militaire | 25 × 25 × 30 | [941ad828](references/941ad828.jpg) | À faire |  |
| B41 | Grand temple de l'Éther | sacré | 39 × 31 × 34 | [ffd902d2](references/ffd902d2.jpg) | À faire |  |
| B42 | Petit sanctuaire | sacré | 13 × 13 × 12 | [3afb9f4b](references/3afb9f4b.jpg) | À faire |  |
| B43 | Mausolée ancestral | sacré | 21 × 17 × 17 | [95680d8b](references/95680d8b.jpg) | À faire |  |
| B44 | Grande bibliothèque | culturel | 29 × 23 × 25 | [bd22f58f](references/bd22f58f.jpg) [4d522985](references/4d522985.jpg) [3c1da049](references/3c1da049.jpg) [0f0034ef](references/0f0034ef.jpg) | À faire | « Bibliothèque sacrée » 31 × 23 × 22 (3c1da049) : on suit le catalogue. |
| B45 | Théâtre d'Aethéria | culturel | 35 × 29 × 22 | [e2bb81c7](references/e2bb81c7.jpg) [d411fb6e](references/d411fb6e.jpg) | À faire | « Oratoire des Jardins » (f302c6bd) : hors catalogue, mis de côté. |
| B46 | Serre d'Éther | agricole | 17 × 13 × 11 | [046836e0](references/046836e0.jpg) [858ff5bc](references/858ff5bc.jpg) [c364be9b](references/c364be9b.jpg) | À faire | « Cloître de méditation » (31476cc1) : hors catalogue, mis de côté. |
| B47 | Ferme urbaine | agricole | 19 × 17 × 10 | [0b026793](references/0b026793.jpg) | À faire |  |
| B48 | Jardin botanique couvert | agricole | 25 × 21 × 17 | [ca9c4f00](references/ca9c4f00.jpg) | À faire |  |
| B49 | Puits d'Éther | énergétique | 80 × 80 × 98 | [6396d279](references/6396d279.jpg) | À faire | La planche le montre en tour-fontaine : on suit la conception officielle du cahier (§34), un gouffre ouvert de 64 blocs. |
| B50 | Station de distribution d'Éther | énergétique | 15 × 13 × 12 | [abf9d611](references/abf9d611.jpg) | À faire |  |
