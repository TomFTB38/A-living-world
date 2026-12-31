#!/usr/bin/env python3
"""Les voix des créatures à partir de vraies prises libres (dossier bruts/, licences dans CREDITS des sons).

Chaque jeu de sons (creature_<espèce>_<événement>) est fait de prises choisies, nettoyées (silence ôté, niveau égalisé,
fondu de fin), parfois transposées (un sanglier, c'est un cochon plus grave ; une bête corrompue, un lion très grave),
et déclinées en variantes de hauteur pour ne jamais entendre deux fois exactement le même cri.
Usage : reels.py [sortie]  (par défaut $SONS_OUT/reels, ou /tmp/sons/reels) ; puis tools/make_bank.py <sortie>.
"""
import os, subprocess, sys, glob, wave
import numpy as np

ICI = os.path.dirname(os.path.abspath(__file__)); B = os.path.join(ICI, 'bruts'); SR = 48000
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ.get('SONS_OUT', '/tmp/sons'), 'reels')
VL, AD = 'voxelibre/', '0ad/'

def charge(f, hauteur=1.0, filtre=''):
    """Décode en mono 48 kHz ; `hauteur` transpose (et change la durée, comme une bande accélérée) ; `filtre` : ffmpeg."""
    af = f'asetrate={int(SR * hauteur)},aresample={SR}' + (',' + filtre if filtre else '')
    x = subprocess.run(['ffmpeg', '-v', 'error', '-i', os.path.join(B, f), '-ac', '1', '-ar', str(SR), '-af', af, '-f', 's16le', '-'], capture_output=True, check=True).stdout
    return np.frombuffer(x, dtype=np.int16).astype(np.float64) / 32768.0

def nettoie(x, niveau):
    """Silence ôté au début et à la fin (sous −40 dB), un fondu de fin, le niveau ramené à `niveau` (valeur efficace de la
    partie forte), la crête bornée à −1 dB."""
    a = np.abs(x); seuil = max(a.max() * 0.01, 1e-4); on = np.nonzero(a > seuil)[0]
    if len(on) == 0: return None
    x = x[max(on[0] - 96, 0): min(on[-1] + 2400, len(x))].copy()
    f = min(len(x) // 4, int(0.06 * SR)); x[-f:] *= np.linspace(1, 0, f) ** 2; x[:48] *= np.linspace(0, 1, 48)
    fort = np.sort(np.abs(x))[int(len(x) * 0.7):]; rms = np.sqrt((fort ** 2).mean()) if len(fort) else 1.0
    x *= niveau / max(rms, 1e-6); c = np.abs(x).max()
    if c > 0.89: x *= 0.89 / c
    return x

def ecrit(nom, x):
    with wave.open(os.path.join(OUT, nom + '.wav'), 'wb') as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes((np.clip(x, -1, 1) * 32767).astype('<i2').tobytes())

# Le registre : jeu → (prises, hauteurs, niveau, filtre). Les niveaux suivent l'audit de la refonte (un cri d'alerte porte
# plus qu'un grognement d'ambiance). Les prises sont dans bruts/, avec leurs licences (voir CREDITS).
def p(*n): return [VL + x if not x.startswith(AD) else x for x in n]
JEUX = {
    # --- ours (VoxeLibre : tbsounddesigns, YleArkisto, CC BY 3.0)
    'creature_bear_idle':   (p('mobs_mc_bear_random.1.ogg', 'mobs_mc_bear_random.2.ogg', 'mobs_mc_bear_random.3.ogg'), [1.0, 0.92], 0.16, ''),
    'creature_bear_alert':  (p('mobs_mc_bear_growl.1.ogg', 'mobs_mc_bear_growl.2.ogg', 'mobs_mc_bear_growl.3.ogg'), [1.0, 0.9], 0.2, ''),
    'creature_bear_attack': (p('mobs_mc_bear_attack.1.ogg', 'mobs_mc_bear_attack.2.ogg'), [1.0, 0.93, 1.05], 0.24, ''),
    'creature_bear_pain':   (p('mobs_mc_bear_hurt.1.ogg'), [1.0, 0.9, 1.08], 0.22, ''),
    'creature_bear_death':  (p('mobs_mc_bear_death.1.ogg'), [1.0, 0.9], 0.22, ''),
    # --- sanglier : cochon plus grave et plus rêche (TenPlus1, MIT ; Wildfire Games, CC BY-SA 3.0)
    'creature_boar_idle':   (p('mobs_pig.ogg', AD + 'pig_10.ogg'), [0.82, 0.76], 0.13, 'lowpass=f=3200'),
    'creature_boar_alert':  (p('mobs_pig_angry.ogg', AD + 'pig_squeal_move.ogg'), [0.8, 0.74], 0.2, 'lowpass=f=3800'),
    'creature_boar_attack': (p('mobs_pig_angry.ogg'), [0.86, 0.78, 0.72], 0.22, 'lowpass=f=4000'),
    'creature_boar_pain':   (p(AD + 'pig_squeal_move.ogg', 'mobs_pig_angry.ogg'), [0.84, 0.92], 0.22, ''),
    'creature_boar_death':  (p(AD + 'pig_death.ogg'), [0.8, 0.86], 0.2, 'lowpass=f=4200'),
    # --- cochon de ferme
    'creature_pig_idle':    (p('mobs_pig.ogg', AD + 'pig_10.ogg'), [1.0, 0.94, 1.06], 0.12, ''),
    'creature_pig_pain':    (p(AD + 'pig_squeal_move.ogg', 'mobs_pig_angry.ogg'), [1.0, 1.06], 0.2, ''),
    'creature_pig_death':   (p(AD + 'pig_death.ogg'), [1.0, 0.95], 0.2, ''),
    # --- vache (Zozzy, Bird_man : CC0 ; Wildfire Games, CC BY-SA 3.0)
    'creature_cow_idle':    (p('mobs_mc_cow.ogg', AD + 'cattle_01.ogg', AD + 'cattle_02.ogg', AD + 'cattle_04.ogg', AD + 'cattle_05.ogg', AD + 'cattle_07.ogg'), [1.0, 0.95], 0.13, ''),
    'creature_cow_pain':    (p('mobs_mc_cow_hurt.ogg'), [1.0, 0.92, 1.06], 0.2, ''),
    'creature_cow_death':   (p(AD + 'cattle_06.ogg', 'mobs_mc_cow_hurt.ogg'), [0.86], 0.18, ''),
    # --- mouton (CC0 ; Blender Foundation, CC BY 3.0 ; Wildfire Games, CC BY-SA 3.0)
    'creature_sheep_idle':  (p('mobs_mc_sheep_random.1.ogg', 'mobs_mc_sheep_random.2.ogg', 'mobs_sheep.ogg', AD + 'sheep_10.ogg'), [1.0, 1.06], 0.11, ''),
    'creature_sheep_pain':  (p('mobs_mc_sheep_damage.ogg'), [1.0, 1.08, 0.94], 0.18, ''),
    'creature_sheep_death': (p('mobs_mc_sheep_damage.ogg'), [0.86], 0.17, ''),
    # --- chèvre, bouquetin (Wildfire Games, CC BY-SA 3.0)
    'creature_ibex_idle':   (p(AD + 'goat_11.ogg', AD + 'goat_12.ogg', AD + 'goat_13.ogg', AD + 'goat_15.ogg', AD + 'goat_16.ogg', AD + 'goat_17.ogg'), [1.0], 0.13, ''),
    'creature_ibex_pain':   (p(AD + 'goat_17.ogg', AD + 'goat_16.ogg'), [1.08, 1.12], 0.2, ''),
    'creature_ibex_death':  (p(AD + 'goat_12.ogg'), [0.86], 0.18, ''),
    # --- cheval (GoodListener, ERH : CC BY 3.0 ; CC0 ; Wildfire Games, CC BY-SA 3.0)
    'creature_horse_idle':  (p('mobs_mc_horse_random.1.ogg', 'mobs_mc_horse_random.2.ogg', AD + 'horse_idle1.ogg', AD + 'horse_idle3.ogg', AD + 'horse_select2.ogg', AD + 'horse_select3.ogg'), [1.0], 0.14, ''),
    'creature_horse_alert': (p(AD + 'horse_attack1.ogg', AD + 'horse_attack2.ogg', AD + 'horse_attack3.ogg'), [1.0], 0.2, ''),
    'creature_horse_pain':  (p('mobs_mc_horse_hurt.ogg', AD + 'horse_11.ogg'), [1.0, 0.94], 0.2, ''),
    'creature_horse_death': (p('mobs_mc_horse_death.ogg', AD + 'horse_death1.ogg', AD + 'horse_death2.ogg'), [1.0], 0.2, ''),
    # --- poule (evsecrets : CC0 ; Wildfire Games, CC BY-SA 3.0)
    'creature_chicken_idle':  (p('mobs_mc_chicken_buck.1.ogg', 'mobs_mc_chicken_buck.2.ogg', 'mobs_mc_chicken_buck.3.ogg', AD + 'chicken_11.ogg', AD + 'chicken_13.ogg'), [1.0], 0.1, ''),
    'creature_chicken_pain':  (p('mobs_mc_chicken_hurt.ogg'), [1.0, 1.08, 0.94], 0.17, ''),
    'creature_chicken_death': (p('mobs_mc_chicken_hurt.ogg'), [0.9], 0.16, ''),
    # --- dromadaire (Wildfire Games, CC BY-SA 3.0)
    'creature_camel_idle':  (p(AD + 'camel_10.ogg'), [1.0, 0.9, 0.82], 0.14, ''),
    'creature_camel_death': (p(AD + 'death_camel_10.ogg'), [1.0, 0.92], 0.18, ''),
    # --- lièvre (kessir : CC0)
    'creature_hare_pain':   (p('mobs_mc_rabbit_death.1.ogg', 'mobs_mc_rabbit_death.3.ogg'), [1.1, 1.0], 0.12, ''),
    'creature_hare_death':  (p('mobs_mc_rabbit_death.1.ogg', 'mobs_mc_rabbit_death.3.ogg'), [0.94], 0.12, ''),
    # --- chauve-souris (suonho : CC BY 3.0 ; toefur : CC0)
    'creature_bat_idle':    (p('mobs_mc_bat_idle.ogg'), [1.0, 1.1, 0.92], 0.08, ''),
    'creature_bat_pain':    (p('mobs_mc_bat_hurt.1.ogg', 'mobs_mc_bat_hurt.2.ogg', 'mobs_mc_bat_hurt.3.ogg'), [1.0], 0.12, ''),
    'creature_bat_death':   (p('mobs_mc_bat_death.ogg'), [1.0, 0.92], 0.12, ''),
    # --- brigands et cavaliers : voix d'hommes (VoxeLibre : CC0 ; Wildfire Games, CC BY-SA 3.0)
    'creature_brigand_attack': (p('mobs_mc_pillager_grunt1.ogg', 'mobs_mc_pillager_grunt2.ogg'), [1.0, 0.9, 1.06], 0.2, ''),
    'creature_brigand_alert':  (p('mobs_mc_pillager_grunt1.ogg'), [0.86, 0.95], 0.22, ''),
    'creature_brigand_pain':   (p('mobs_mc_pillager_ow1.ogg', 'mobs_mc_pillager_ow2.ogg', AD + 'death_16.ogg', AD + 'death_11.ogg'), [1.0, 0.92], 0.2, ''),
    'creature_brigand_death':  (p(*[AD + 'male_death_%02d.ogg' % k for k in (11, 12, 19, 25, 26, 27, 34, 35, 36, 37, 39, 40, 42, 49, 51, 52, 55, 57, 58)]), [1.0], 0.2, ''),
    # --- rôdeur (le mort-vivant des nuits ; Under7dude, haratman : CC0)
    'creature_rodeur_idle':   (p('mobs_mc_zombie_growl.ogg'), [1.0, 0.88, 0.8], 0.14, ''),
    'creature_rodeur_alert':  (p('mobs_mc_zombie_growl.ogg'), [0.92, 1.06], 0.2, ''),
    'creature_rodeur_pain':   (p('mobs_mc_zombie_hurt.ogg'), [1.0, 0.9, 1.08], 0.2, ''),
    'creature_rodeur_death':  (p('mobs_mc_zombie_death.ogg'), [1.0, 0.9], 0.2, ''),
    # --- araignée des cavernes (columbia23 : CC BY 3.0 ; Darsycho : CC0)
    'creature_araignee_idle':   (p('mobs_mc_spider_random.ogg'), [1.0, 0.9, 1.1], 0.1, ''),
    'creature_araignee_attack': (p('mobs_mc_spider_attack.1.ogg', 'mobs_mc_spider_attack.2.ogg'), [1.0, 0.92], 0.16, ''),
    'creature_araignee_pain':   (p('mobs_mc_spider_hurt.1.ogg', 'mobs_mc_spider_hurt.2.ogg', 'mobs_mc_spider_hurt.3.ogg'), [1.0], 0.18, ''),
    'creature_araignee_death':  (p('mobs_mc_spider_death.ogg'), [1.0, 0.9], 0.18, ''),
    # --- rampant, fouisseur (rubberduck : CC0)
    'creature_rampant_idle':  (p('mobs_mc_endermite_random.1.ogg'), [0.8, 0.7], 0.09, 'lowpass=f=3000'),
    'creature_rampant_pain':  (p('mobs_mc_endermite_hurt.1.ogg', 'mobs_mc_endermite_hurt.2.ogg', 'mobs_mc_endermite_hurt.3.ogg'), [0.8], 0.15, 'lowpass=f=3500'),
    'creature_rampant_death': (p('mobs_mc_endermite_death.1.ogg', 'mobs_mc_endermite_death.2.ogg'), [0.78], 0.15, 'lowpass=f=3500'),
    # --- squelettes, noyés, archers morts (kantouth/Baŝto : CC BY 3.0 ; spookymodem, Cribbler : CC0)
    'creature_squelette_pain':  (p('mobs_mc_skeleton_hurt.ogg'), [1.0, 0.9, 1.1], 0.16, ''),
    'creature_squelette_death': (p('mobs_mc_skeleton_death.ogg'), [1.0, 0.92], 0.18, ''),
    # --- spectres (pauliw : CC0)
    'creature_fantome_pain':  (p('mobs_mc_vex_hurt.ogg'), [1.0, 0.82, 0.7], 0.14, 'aecho=0.6:0.5:60:0.4'),
    'creature_fantome_death': (p('mobs_mc_vex_death.ogg'), [0.8, 0.66], 0.15, 'aecho=0.6:0.5:80:0.45'),
    # --- ver des sables (TenPlus1 : MIT)
    'creature_ver_idle':      (p('mobs_sandmonster.ogg'), [0.8, 0.7], 0.12, 'lowpass=f=2500'),
    'creature_ver_pain':      (p('mobs_mc_endermite_hurt.1.ogg', 'mobs_mc_endermite_hurt.2.ogg'), [0.55, 0.5], 0.16, 'lowpass=f=1800'),
    'creature_ver_death':     (p('mobs_sandmonster.ogg'), [0.6], 0.16, 'lowpass=f=1800'),
    # --- bête corrompue : un rugissement très grave (Wildfire Games, CC BY-SA 3.0)
    'creature_bete_alert':    (p(AD + 'lion_select1.ogg'), [0.72, 0.64], 0.24, 'lowpass=f=3000'),
    'creature_bete_attack':   (p(AD + 'lion_select1.ogg', 'mobs_mc_bear_attack.2.ogg'), [0.8, 0.7], 0.24, 'lowpass=f=3500'),
    'creature_bete_pain':     (p('mobs_mc_bear_hurt.1.ogg'), [0.8, 0.72], 0.22, ''),
    'creature_bete_death':    (p('mobs_mc_bear_death.1.ogg'), [0.76], 0.22, ''),
}

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for f in glob.glob(os.path.join(OUT, '*.wav')): os.remove(f)
    n = 0
    for jeu, (prises, hauteurs, niveau, filtre) in JEUX.items():
        k = 0
        for h in hauteurs:
            for f in prises:
                if k >= 8: break
                x = nettoie(charge(f, h, filtre), niveau)
                if x is None or len(x) < SR * 0.05: continue
                k += 1; ecrit('%s_%02d' % (jeu, k), x); n += 1
    print(n, 'sons dans', OUT)
