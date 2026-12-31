#!/usr/bin/env python3
"""Les voix des créatures à partir de vraies prises libres (dossier bruts/, licences dans CREDITS des sons).

Chaque jeu de sons (creature_<espèce>_<événement>) est fait de prises choisies, nettoyées (silence ôté, niveau égalisé,
fondu de fin), parfois transposées (un sanglier, c'est un cochon plus grave ; une bête corrompue, un lion très grave),
et déclinées en variantes de hauteur pour ne jamais entendre deux fois exactement le même cri.
Usage : reels.py [sortie [préfixes de jeux…]]  (par défaut $SONS_OUT/reels, ou /tmp/sons/reels) ; puis tools/make_bank.py <sortie>.
"""
import os, subprocess, sys, glob, wave
import numpy as np

ICI = os.path.dirname(os.path.abspath(__file__)); B = os.path.join(ICI, 'bruts'); SR = 48000
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ.get('SONS_OUT', '/tmp/sons'), 'reels')
VL, AD = 'voxelibre/', '0ad/'

def charge(f, hauteur=1.0, filtre=''):
    """Décode en mono 48 kHz ; `hauteur` transpose (et change la durée, comme une bande accélérée) ; `filtre` : ffmpeg."""
    seg = []
    if '@' in f: f, t = f.split('@'); t0, t1 = t.split('-'); seg = ['-ss', t0, '-to', t1]   # « fichier@t0-t1 » : un passage seulement
    af = f'asetrate={int(SR * hauteur)},aresample={SR}' + (',' + filtre if filtre else '')
    x = subprocess.run(['ffmpeg', '-v', 'error'] + seg + ['-i', os.path.join(B, f), '-ac', '1', '-ar', str(SR), '-af', af, '-f', 's16le', '-'], capture_output=True, check=True).stdout
    return np.frombuffer(x, dtype=np.int16).astype(np.float64) / 32768.0

def nettoie(x, niveau, maxi=4.0):
    """Silence ôté au début et à la fin (sous −40 dB), un fondu de fin, le niveau ramené à `niveau` (valeur efficace de la
    partie forte), la crête bornée à −1 dB."""
    a = np.abs(x); seuil = max(a.max() * 0.01, 1e-4); on = np.nonzero(a > seuil)[0]
    if len(on) == 0: return None
    x = x[max(on[0] - 96, 0): min(on[-1] + 2400, len(x), max(on[0] - 96, 0) + int(maxi * SR))].copy()   # au plus `maxi` secondes
    coupe = on[-1] + 2400 - max(on[0] - 96, 0) > int(maxi * SR); f = min(len(x) // 4, int((0.25 if coupe else 0.06) * SR));   # coupé avant la fin : fondu plus long x[-f:] *= np.linspace(1, 0, f) ** 2; x[:96] *= np.linspace(0, 1, 96)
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

# ——— Le combat (0 A.D., © Wildfire Games, CC BY-SA 3.0) : mêmes noms de jeux que la synthèse de la phase 3, qu'ils remplacent.
# Un 5e terme mêle une seconde couche sous la prise : (prises, hauteur, gain, filtre) ; « ting » ajoute le tintement pur de la
# parade parfaite (toujours la même famille de hauteur, pour qu'on la reconnaisse).
C = '0ad/combat/'
def c(*n): return [C + x for x in n]
def k(base, *nums):
    """Les prises n° (de 1 à n, dans l'ordre des fichiers ; au-delà, on reboucle) d'une famille de 0 A.D."""
    L = sorted(os.path.basename(f) for f in glob.glob(os.path.join(B, C, base + '_[0-9]*.ogg')))
    return c(*[L[(i - 1) % len(L)] for i in nums])
EPEE = k('sword_attack', *range(1, 16)); LANCE = k('spear_attack', *range(1, 16)) + k('pike_attack', 1, 2, 3, 4, 5, 6)
CHOC = c(*['swordhit_%s.ogg' % i for i in ('10', '10a', '11', '11a', '11b', '12', '12a', '12b', '13a', '13b', '14a', '14b', '15', '15a', '15b')])
ARC = k('bow_attack', *range(1, 13))
COMBAT = {
    # les souffles : l'air fendu par la lame, plus grave et plus long pour les armes lourdes
    'cbt_swing_leger':      (EPEE, [1.18, 1.1], 0.1, 'highpass=f=300'),
    'cbt_swing_leger_fort': (EPEE[::-1], [1.08, 1.0], 0.13, 'highpass=f=250'),
    'cbt_swing_moyen':      (EPEE, [1.0, 0.94], 0.11, ''),
    'cbt_swing_moyen_fort': (EPEE[::-1], [0.9, 0.86], 0.14, ''),
    'cbt_swing_lourd':      (k('pike_attack', *range(1, 16)), [0.78, 0.72], 0.13, 'lowpass=f=5000'),
    'cbt_swing_lourd_fort': (k('pike_attack', *range(15, 0, -1)), [0.7, 0.64], 0.16, 'lowpass=f=4500'),
    'cbt_swing_lance':      (LANCE, [1.0, 1.06], 0.11, ''),
    'cbt_swing_lance_fort': (LANCE[::-1], [0.9, 0.84], 0.14, ''),
    'cbt_swing_main':       (k('jav_attack', 1, 2, 3, 4, 5, 6), [0.85, 0.78], 0.09, 'lowpass=f=3500'),
    'cbt_riposte':          (EPEE, [1.3], 0.13, 'highpass=f=600'),
    # les impacts selon la cible et le tranchant
    'cbt_hit_chair_tranchant':   (k('fleshstab', 1, 2, 3) + k('fleshimp', 1, 2), [1.0, 0.92], 0.2, ''),
    'cbt_hit_chair_contondant':  (k('fleshimp', 1, 2, 3), [0.82, 0.74, 0.9], 0.22, 'lowpass=f=3500', (k('shield_wood', 1, 2, 3), 0.55, 0.3, 'lowpass=f=700')),
    'cbt_hit_armure_tranchant':  (k('shield_metal', *range(1, 9)), [1.0], 0.2, '', (k('fleshimp', 1, 2, 3), 0.9, 0.35, 'lowpass=f=1500')),
    'cbt_hit_armure_contondant': (k('sling_metal', *range(1, 9)), [0.85], 0.22, '', (k('shield_wood', 4, 5, 6), 0.6, 0.4, 'lowpass=f=900')),
    'cbt_hit_metal_tranchant':   (CHOC, [0.86], 0.2, 'lowpass=f=6000'),
    'cbt_hit_metal_contondant':  (k('sling_metal', *range(5, 13)), [0.7], 0.22, 'lowpass=f=4500', (k('shield_metal', 9, 10, 11), 0.6, 0.35, 'lowpass=f=3000')),
    'cbt_hit_bois_tranchant':    (k('arrow_wood', *range(1, 9)), [0.85], 0.2, '', (k('shield_wood', 7, 8, 9), 0.8, 0.5, '')),
    'cbt_hit_bois_contondant':   (k('shield_wood', *range(1, 9)), [0.8], 0.22, ''),
    'cbt_hit_pierre_tranchant':  (k('sling_stone', *range(1, 9)), [0.9], 0.2, ''),
    'cbt_hit_pierre_contondant': (k('sling_stone', *range(5, 13)), [0.7], 0.22, 'lowpass=f=5000', (k('shield_wood', 10, 11, 12), 0.6, 0.4, 'lowpass=f=800')),
    'cbt_hit_os_tranchant':      (k('sling_wood', *range(1, 9)), [1.3], 0.18, 'highpass=f=300', (k('arrow_stone', 1, 2, 3), 1.2, 0.3, '')),
    'cbt_hit_os_contondant':     (k('shield_wood', *range(9, 17)), [1.25], 0.2, 'highpass=f=250'),
    # parades, boucliers
    'cbt_bloc_bois':      (k('shield_wood', *range(1, 9)), [0.72], 0.22, '', (k('fleshimp', 1, 2, 3), 0.7, 0.3, 'lowpass=f=800')),
    'cbt_bloc_fer':       (k('shield_metal', *range(1, 9)), [0.78], 0.22, 'lowpass=f=6000', (k('shield_wood', 1, 2, 3), 0.75, 0.5, '')),
    'cbt_bloc_acier':     (CHOC, [0.95], 0.22, ''),
    'cbt_bloque':         (k('shield_metal', *range(8, 16)), [0.82], 0.2, 'lowpass=f=5000', (k('shield_wood', 4, 5, 6), 0.8, 0.5, '')),
    'cbt_garde_brisee':   (CHOC, [0.72, 0.66], 0.26, 'lowpass=f=5000', (k('shield_metal', 1, 2, 3, 4), 0.62, 0.7, 'lowpass=f=3500')),
    'cbt_parade_parfaite': (CHOC, [1.05], 0.22, '', 'ting'),
    # l'arc : la corde qui se tend (le début de la prise), puis le départ et le vol (la suite)
    'cbt_arc_tendre':     ([a + '@0.25-1.08' for a in ARC], [1.0], 0.07, 'highpass=f=120'),
    'cbt_arc_decoche':    ([a + '@1.05-2.6' for a in ARC], [1.0], 0.13, ''),
    'cbt_fleche_bois':    (k('arrow_wood', *range(9, 22)), [1.0], 0.18, ''),
    'cbt_fleche_pierre':  (k('arrow_stone', 1, 2, 4, 5, 6, 7, 8, 9, 10), [1.0], 0.17, ''),
    'cbt_fleche_terre':   (k('arrow_dirt', *range(1, 19)), [1.0], 0.13, ''),
    'cbt_fleche_chair':   (k('fleshstab', 1, 2, 3), [1.1, 1.2], 0.18, ''),
    # le joueur touché
    'joueur_touche_coup': (k('fleshimp', 1, 2, 3), [0.88, 0.8], 0.2, 'lowpass=f=4000'),
    'joueur_touche_lame': (k('fleshstab', 1, 2, 3), [0.95, 0.88], 0.2, ''),
}
JEUX.update(COMBAT)

# ——— Phase 6 : les animaux qui manquaient et les éléments du décor (chacun son bruit, à sa place)
AM, AN, MC, OM, AA = 'ambience/', 'animalia/', 'mineclonia/', 'omarchy/', '0ad/ambiant/'
DECOR = {
    # les oiseaux chanteurs dans les arbres, le jour (Animalia, MIT ; PsychoBird, reinsamba : CC BY 3.0 ; UncleSigmund : CC0)
    'amb_oiseau':     ([AN + f'animalia_{o}.{i}.ogg' for o in ('bluebird', 'cardinal', 'goldfinch') for i in (1, 2, 3)] + [AM + 'cardinal.ogg', AM + 'robin.ogg', AM + 'bluejay.ogg@0-3.2', AM + 'bluejay.ogg@3.2-6.5'], [1.0], 0.06, 'highpass=f=900'),
    'amb_hibou':      ([AM + 'hornedowl.ogg'], [1.0, 0.94, 1.05], 0.08, 'highpass=f=150'),   # Mike Koenig, CC BY 3.0
    'amb_grenouille': ([AN + f'animalia_frog_{i}.ogg' for i in (1, 2, 3)], [1.0, 0.9, 1.1], 0.07, ''),
    'amb_goutte':     ([AM + 'drippingwater1.ogg', AM + 'drippingwater2.ogg'], [1.0, 1.15, 0.88, 1.3], 0.07, ''),   # kddekadenz, CC0
    'amb_tonnerre':   ([OM + f'tonnerre_{i}.ogg' for i in (1, 2, 3, 4, 5)] + [AA + 'thunder_10.ogg', AA + 'thunder_11.ogg'], [1.0], 0.2, 'highpass=f=30'),
    'amb_rafale':     ([AA + 'windgust_11.ogg'], [1.0, 0.9, 1.1], 0.1, ''),
    # le corbeau (inchadney, CC BY 3.0), le renard (un coyote, plus aigu : rogerforeman, CC BY 3.0), le dauphin (Mineclonia, CC0)
    'creature_crow_idle':     ([AM + 'craw.ogg'], [1.0, 0.94, 1.06], 0.12, 'highpass=f=200'),
    'creature_fox_idle':      ([AM + 'coyote.ogg'], [1.22, 1.3, 1.15], 0.11, 'highpass=f=300'),
    'creature_dolphin_idle':  ([MC + 'mobs_mc_dolphin_whistle.1.ogg', MC + 'mobs_mc_dolphin_whistle.2.ogg'], [1.0, 1.07, 0.94], 0.1, ''),
    'creature_dolphin_attack': ([MC + 'mobs_mc_dolphin_attack.1.ogg', MC + 'mobs_mc_dolphin_attack.2.ogg'], [1.0, 0.94], 0.12, ''),
    'creature_dolphin_pain':  ([MC + 'mobs_mc_dolphin_hurt.ogg'], [1.0, 1.08, 0.93], 0.13, ''),
    'creature_dolphin_death': ([MC + 'mobs_mc_dolphin_dying.ogg'], [1.0, 0.94], 0.13, ''),
}
JEUX.update(DECOR)
# Les nappes en boucle : (prise, début, durée, niveau efficace). Le niveau reprend celui des anciennes boucles, pour que les
# volumes réglés dans le moteur restent justes. Mono, 32 kHz ; le moteur les élargit en lisant la boucle en deux points.
NAPPES = {
    'wind':  (OM + 'wind.ogg', 5.0, 40.0, 0.125),     # felix.blume, CC0
    'rain':  (OM + 'rain.ogg', 5.0, 40.0, 0.058),     # richwise, CC0
    'rain_toit': (OM + 'window.ogg', 5.0, 40.0, 0.058),   # la pluie entendue d'un abri (RutgerMuller, CC0)
    'brook': (OM + 'stream.ogg', 5.0, 30.0, 0.043),   # IceVFX, CC0
    'fall':  (AA + 'waterfall_31.ogg', 1.0, 22.0, 0.11),
    'waves': (OM + 'waves.ogg', 5.0, 45.0, 0.11),     # SecureSubset, CC0
    'crickets': (OM + 'crickets.ogg', 5.0, 40.0, 0.05),   # felix.blume, CC0
}
FONDU = 3.0
def nappe(f, t0, d, niveau):
    """Une boucle sans couture : la fin se fond dans le début (fondu de puissance constante de FONDU secondes)."""
    x = charge(f'{f}@{t0}-{t0 + d + FONDU}'); L, X = int(d * SR), int(FONDU * SR)
    x = x[:L + X] if len(x) >= L + X else np.pad(x, (0, L + X - len(x)))
    x = x - x.mean(); a = np.sin(np.linspace(0, np.pi / 2, X)); y = x[:L].copy(); y[:X] = x[:X] * a + x[L:L + X] * np.cos(np.linspace(0, np.pi / 2, X))
    y *= niveau / max(np.sqrt((y ** 2).mean()), 1e-6); c = np.abs(y).max()
    if c > 0.95: y *= 0.95 / c
    # rééchantillonnée ici à 32 kHz (le format de la banque) pour que la couture reste exacte
    n = int(len(y) * 32000 / SR); y = np.interp(np.arange(n) * SR / 32000, np.arange(len(y)), np.concatenate([y, y[:1]])[:len(y)])
    return y

def ting():
    """Le tintement de la parade parfaite : un la (880 Hz) clair et ses partiels, bref."""
    t = np.arange(int(0.9 * SR)) / SR; f = 880.0 * np.random.uniform(0.985, 1.015)
    return sum(a * np.sin(2 * np.pi * f * m * t) * np.exp(-t / d) for m, a, d in ((1, 1, 0.35), (2.0, 0.4, 0.22), (2.76, 0.25, 0.15), (4.07, 0.1, 0.08))) * np.minimum(t / 0.004, 1)   # 4 ms d'attaque, pas de clic

def fabrique(f, h, filtre, niveau, sous, i, maxi=4.0):
    x = charge(f, h, filtre)
    if sous == 'ting': y = ting() * 0.3 * np.abs(x).max()
    elif sous: L, hs, g, fs = sous; y = charge(L[i % len(L)], hs, fs); y = y / max(np.abs(y).max(), 1e-6) * np.abs(x).max() * g
    else: y = None
    if y is not None: n = max(len(x), len(y)); x = np.pad(x, (0, n - len(x))) + np.pad(y, (0, n - len(y)))
    return nettoie(x, niveau, maxi)

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for f in glob.glob(os.path.join(OUT, '*.wav')): os.remove(f)
    n = 0
    np.random.seed(5)
    seuls = sys.argv[2:]   # reels.py <sortie> [préfixes…] : ne refaire que ces jeux
    for jeu, (prises, hauteurs, niveau, filtre, *sous) in JEUX.items():
        if seuls and not any(jeu.startswith(p) for p in seuls): continue
        k = 0
        for h in hauteurs:
            for f in prises:
                if k >= 8: break
                x = fabrique(f, h, filtre, niveau, sous[0] if sous else None, k, 1.4 if 'garde' in jeu else 0.9 if jeu in COMBAT else 4.0)   # un impact ne traîne pas
                if x is None or len(x) < SR * 0.05: continue
                k += 1; ecrit('%s_%02d' % (jeu, k), x); n += 1
    for nom, (f, t0, d, niveau) in NAPPES.items():
        if seuls and not any(('boucle_' + nom).startswith(p) for p in seuls): continue
        y = nappe(f, t0, d, niveau)
        with wave.open(os.path.join(OUT, f'boucle_{nom}_01.wav'), 'wb') as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(32000); w.writeframes((np.clip(y, -1, 1) * 32767).astype('<i2').tobytes())
        n += 1
    print(n, 'sons dans', OUT)
