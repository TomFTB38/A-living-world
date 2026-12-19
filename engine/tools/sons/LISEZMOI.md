# Refonte des sons : outils

Tout se refait d'une commande, à l'identique (graine fixe), sans rien télécharger.

| Script | Rôle |
| --- | --- |
| `matieres.py <blocs.tsv> <sortie.rs>` | classe chaque bloc dans une des 83 matières sonores ; écrit `core/src/matieres_data.rs`. Le TSV vient de `cargo run --release --example audit_sons`. |
| `inventaire.py`, `registre.py` (+ `registre2.py`, `params.py`), `couverture.py` | l'inventaire, le registre des événements (fiches FR, prompts EN) et le rapport de couverture du classeur « A Living World — inventaire des sons ». |
| `synth.py` | la boîte à outils : modes amortis, voix à formants, granulaire sur les prises de `assets/sounds`, écriture WAV 48 kHz 24 bits. |
| `proto_materiaux.py`, `proto_vivant.py`, `proto_amb_pouvoir.py` | le prototype de la phase 1 (fichiers maîtres dans `$SONS_OUT`, par défaut `/tmp/sons/proto`). |
| `qa.py <dossier>` | contrôle : silence, saturation, attaque ou fin coupée, composante continue, doublons, raccord des boucles. |
| `demos.py` | les extraits d'écoute. |

Puis `python3 tools/make_bank.py <dossier des maîtres>` (depuis `engine/`) range tout dans `game/assets/bank.bin` (32 kHz, 16 bits) : les anciens sons restent, les nouveaux s'ajoutent.
Les maîtres ne sont pas versionnés : ils se régénèrent à l'identique par ces scripts.
