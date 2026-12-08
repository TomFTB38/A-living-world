# A Living World : consignes de travail

- Répondre en français ; le propriétaire n'est pas développeur : montrer de vraies captures, dire honnêtement ce qui est vérifié ou non.
- Ne jamais prétendre qu'un système fonctionne sans l'avoir implémenté et vérifié ; ne rien supprimer sans justification.
- Bâtiments : aucune partie ne flotte ; tout touche le sol ou la structure (une lanterne pend à une chaîne). À vérifier
  avec `engine/tools/flottants.py` (voir son en-tête) après toute construction dans Aethéria.

## Deux plateformes : Windows et Mac
Chaque envoi sur `main` compile le jeu sur les deux, et une modification n'est terminée que si **les deux** réussissent :
- `.github/workflows/windows.yml` (« Moteur Windows ») : tests du cœur, compilation, captures listées dans
  `engine/captures.txt`, déposées sur la branche `captures`, publication `moteur-dev`.
- `.github/workflows/macos.yml` (« Moteur Mac ») : programme universel (puces Apple et Intel), application signée
  localement, capture de contrôle `mac_jeu.bmp` sur la branche `captures-mac`, publication `moteur-mac`.
- Toute modification du rendu (`engine/game/src/gpu.rs`, shaders) se vérifie sur les deux captures : la puce du Mac
  virtuel ignore `base_vertex` et `first_instance` (passer par `piece()` qui décale les tampons).
- Code propre à une plateforme : `#[cfg(target_os = "macos")]` / `"windows"` (ex. `beside_exe` : sur Mac, les données
  vont dans `~/Library/Application Support/A Living World`).
