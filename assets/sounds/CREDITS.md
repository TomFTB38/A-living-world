# Sons du jeu

Prises de son réelles, retravaillées (calage, niveau, fondus) par `tools/make_sounds.py`.

| Fichiers | Source | Licence |
| --- | --- | --- |
| wood, soft, woodl, plank, metal, glass, rockhi, knock, plankdry, stepstone, stepgrass | Kenney, Impact Sounds (certains filtrés) | CC0 1.0 |
| sand | worthahep88, freesound.org/people/worthahep88/sounds/319224 | CC0 1.0 |
| gravel, crumble | lolamadeus, freesound.org/people/lolamadeus/sounds/179341 | CC0 1.0 |
| chopdry | Sheyvan, freesound.org/people/Sheyvan/sounds/476113 | CC0 1.0 |
| leaf | blukotek, freesound.org/people/blukotek/sounds/251660 | CC0 1.0 |
| loop_brook, loop_fall (eau) | Yuval, freesound.org/people/Yuval/sounds/197023 | CC0 1.0 |
| crack | Benboncan, freesound.org/people/Benboncan/sounds/71823 | CC BY 3.0 |
| splash | AGFX, freesound.org/people/AGFX/packs/1253 | CC BY 3.0 |
| hurt | sonictechtonic, freesound.org/people/sonictechtonic/sounds/241872 | CC BY 3.0 |

Les crédits des fichiers CC BY 3.0 doivent figurer dans le jeu publié.
Les fichiers freesound viennent des dépôts Minetest Game, dont les notices donnent ces auteurs et licences.
Les sons CC BY-SA des dépôts Minetest Game ne sont pas utilisés.

blade, whoosh, puff, snort, loop_wind, loop_rain et le grondement de loop_fall sont générés par `tools/make_sounds.py`.
creak, latch et clunk (portes et coffres) sont générés par `tools/make_sounds_portes.py`.

Refonte des sons (prototype de la phase 1 : herbe, pierre, plancher, fer, pierre d'Éther, loup, golem de cristal, forêt tempérée de jour, télékinésie) : synthèse originale du projet par `engine/tools/sons` (modèles modaux, voix à formants, granulaire), qui réutilise en couches les prises ci-dessus (CC0, et crack en CC BY 3.0, déjà crédité). Aucun autre enregistrement extérieur.

## Voix des créatures (refonte des sons, phase 4)

De vraies prises, nettoyées, égalisées, parfois transposées ou filtrées, et déclinées en variantes de hauteur par
`engine/tools/sons/reels.py` (les prises d'origine et leurs notices de licence sont dans `engine/tools/sons/bruts/`).

| Jeux (`creature_*`) | Prises | Auteur | Licence |
| --- | --- | --- | --- |
| bear (idle, alert) | mobs_mc_bear_random, mobs_mc_bear_growl | tbsounddesigns (freesound.org/people/tbsounddesigns) | CC BY 3.0 |
| bear (attack, pain, death), bete (attack, pain, death) | mobs_mc_bear_attack, _hurt, _death | YleArkisto (freesound.org/people/YleArkisto/sounds/249441) | CC BY 3.0 |
| horse (idle) | mobs_mc_horse_random.1 | GoodListener (freesound.org/people/GoodListener/sounds/322454) | CC BY 3.0 |
| horse (death) | mobs_mc_horse_death | GoodListener (freesound.org/people/GoodListener/sounds/322445) | CC BY 3.0 |
| horse (idle) | mobs_mc_horse_random.2 | ERH (freesound.org/people/ERH/sounds/32043) | CC BY 3.0 |
| sheep (idle) | mobs_sheep | Blender Foundation | CC BY 3.0 |
| araignee (idle, attack, death) | mobs_mc_spider_random, _attack, _death | columbia23 (freesound.org/people/columbia23/sounds/395395) | CC BY 3.0 |
| bat (idle) | mobs_mc_bat_idle | suonho (freesound.org/people/suonho/sounds/59344) | CC BY 3.0 |
| boar, pig (idle, alert, attack, pain) ; ver | mobs_pig, mobs_pig_angry, mobs_sandmonster | TenPlus1 (mobs_redo) | MIT |
| cow, sheep, pig, boar, horse, chicken, camel, ibex, bete, brigand | cattle, sheep, pig, horse, chicken, camel, goat, lion, death_*, male_death_* | 0 A.D., © Wildfire Games (wildfiregames.com) | CC BY-SA 3.0 |
| cow | mobs_mc_cow, mobs_mc_cow_hurt | Zozzy, Bird_man | CC0 |
| chicken | mobs_mc_chicken_buck, _hurt | evsecrets | CC0 |
| hare | mobs_mc_rabbit_death | kessir | CC0 |
| bat (pain, death) | mobs_mc_bat_hurt, _death | toefur | CC0 |
| araignee (pain) | mobs_mc_spider_hurt | Darsycho | CC0 |
| rodeur | mobs_mc_zombie_growl, _hurt, _death | Under7dude, haratman | CC0 |
| squelette | mobs_mc_skeleton_hurt, _death | Cribbler, spookymodem | CC0 |
| fantome | mobs_mc_vex_hurt, _death | pauliw | CC0 |
| rampant, ver (pain) | mobs_mc_endermite_* | rubberduck | CC0 |
| brigand, horse (pain), sheep (idle, pain) | mobs_mc_pillager_*, mobs_mc_horse_hurt, mobs_mc_sheep_* | VoxeLibre (sons non attribués : CC0) | CC0 |

## Combat (refonte des sons, phase 5)

Souffles des armes, impacts selon la cible, parades et boucliers, garde brisée, arc et flèches, coups reçus : de vraies
prises de 0 A.D. (© Wildfire Games, wildfiregames.com, CC BY-SA 3.0 : sword_attack, spear_attack, pike_attack,
jav_attack, swordhit, bow_attack, arrow_*, flesh*, shield_*, sling_*), retravaillées par `engine/tools/sons/reels.py`
(transposées, filtrées, parfois deux prises mêlées ; la parade parfaite garde un tintement pur ajouté). Les sons d'éther
et l'arme qui casse restent de synthèse.

## Ambiances, décor, dernières voix, musique de combat (refonte des sons, phase 6)

Nappes en boucle (remplacent les anciennes `loop_*`), coupées et bouclées par `engine/tools/sons/reels.py` :

| Nappe | Prise | Auteur | Licence |
| --- | --- | --- | --- |
| vent | Wind on bushes… (freesound.org/s/711106) | felix.blume | CC0 |
| pluie | Soft rain on a tile roof (freesound.org/s/466241) | richwise | CC0 |
| pluie entendue d'un abri | Rain from Half Open Window 2 (freesound.org/s/158689) | RutgerMuller | CC0 |
| ruisseau | Relaxing River Sound (freesound.org/s/722875) | IceVFX | CC0 |
| vagues | Crashing Waves - Pacific Ocean (freesound.org/s/817075) | SecureSubset | CC0 |
| grillons | Crickets (close recording) (freesound.org/s/476672) | felix.blume | CC0 |
| chute d'eau | waterfall_31 | 0 A.D., © Wildfire Games | CC BY-SA 3.0 |

Ces boucles CC0 viennent du dépôt omarchy-ambient (github.com/funcoder/omarchy-ambient) ; seuls des extraits sont gardés
dans `bruts/omarchy/`.

| Jeux | Prises | Auteur | Licence |
| --- | --- | --- | --- |
| amb_tonnerre | roulements coupés dans Rain and Thunder Ambience Tübingen (freesound.org/s/369547) ; thunder_10, _11 | Sheyvan ; 0 A.D. | CC0 ; CC BY-SA 3.0 |
| amb_rafale | windgust_11 | 0 A.D., © Wildfire Games | CC BY-SA 3.0 |
| amb_oiseau | animalia_bluebird, _cardinal, _goldfinch | ElCeejo (Animalia, github.com/ElCeejo/animalia) | MIT |
| amb_oiseau | best cardinal bird (soundbible.com/1515) | PsychoBird | CC BY 3.0 |
| amb_oiseau | robin2 (freesound.org/people/reinsamba/sounds/32479) | reinsamba | CC BY 3.0 |
| amb_oiseau | bluejay (freesound.org/people/UncleSigmund/sounds/42382) | UncleSigmund | CC0 |
| amb_hibou | Horned Owl (soundbible.com/1851) | Mike Koenig | CC BY 3.0 |
| amb_grenouille | animalia_frog_* | ElCeejo (Animalia) | MIT |
| amb_goutte | drippingwater (Dripping Water Mod) | kddekadenz | CC0 |
| creature_crow_idle | Craw (freesound.org/people/inchadney/sounds/52450) | inchadney | CC BY 3.0 |
| creature_fox_idle | coyote2 (freesound.org/people/rogerforeman/sounds/68068), transposé plus aigu | rogerforeman | CC BY 3.0 |
| creature_dolphin_* | mobs_mc_dolphin_* | Mineclonia (sons non attribués : CC0, notice `bruts/mineclonia/`) | CC0 |

Les prises soundbible et freesound ci-dessus ont été réunies par le mod Ambience de TenPlus1 (notice :
`bruts/ambience/SoundLicenses.txt`). La musique, y compris la musique de combat adaptative, reste composée par le jeu.

Les prises VoxeLibre viennent de `mods/ENTITIES/mobs_mc/sounds` (notice : `bruts/voxelibre/LICENCES-VoxeLibre-mobs_mc.md`).
Les prises 0 A.D. viennent de `binaries/data/mods/public/audio` ; leur licence (CC BY-SA 3.0,
creativecommons.org/licenses/by-sa/3.0) s'applique aux sons modifiés qui en sont tirés, distribués sous la même licence,
pas au reste du jeu. Tous ces auteurs figurent dans l'écran « Crédits » du jeu.

Police de l'interface : Inter, SIL Open Font License 1.1.
