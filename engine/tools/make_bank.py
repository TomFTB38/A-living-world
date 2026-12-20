#!/usr/bin/env python3
"""Rassemble les sons en une banque PCM : le moteur n'a ainsi besoin d'aucun décodeur.
Sets : nom, fréquence, canaux, boucle ; échantillons 16 bits. Les boucles sont découpées exactement sur leur période."""
import subprocess, glob, os, struct, re
import numpy as np
SR = 32000; D = '../assets/sounds'; LOOPS = {'wind': 12, 'rain': 12, 'brook': 10.962, 'fall': 16.567}; PAD = 0.25
def dec(f, ch):
    return np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', f, '-ac', str(ch), '-ar', str(SR), '-f', 's16le', '-'], capture_output=True, check=True).stdout, dtype=np.int16)
out = [b'ALWB']; n = 0
for f in sorted(glob.glob(D + '/*.mp3')):
    name = os.path.basename(f)[:-4]; loop = name.startswith('loop_')
    ch = 2 if name in ('loop_wind', 'loop_rain') else 1; x = dec(f, ch)
    if loop:
        k = name[5:]; a = int(PAD * SR) * ch; b = a + int(LOOPS[k] * SR) * ch; x = x[a:b]
    else:
        on = np.nonzero(np.abs(x) > 320)[0]; x = x[max(on[0] - 16, 0):]
    b = name.encode(); out.append(struct.pack('<B', len(b)) + b + struct.pack('<BBI', ch, loop, len(x)) + x.tobytes()); n += 1
# Sons de la refonte (engine/tools/sons) : WAV maîtres 48 kHz, ramenés au format de la banque.
# Les boucles : le maintien des pouvoirs ; tout le reste, des sons brefs rangés par jeu (nom sans le numéro).
import sys
# les sons de la refonte sont rangés en IMA ADPCM (4 bits) : le codeur est en C (tools/sons/adpcm.c), compilé à la volée
ADPCM = '/tmp/alw_adpcm'
if not os.path.exists(ADPCM): subprocess.run(['cc', '-O2', '-o', ADPCM, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'sons', 'adpcm.c')], check=True)
BOUCLES = {'power_ether_telekinesis_loop_01': ('tk', 1)}
ECARTES = ('amb_foret_temperee_jour',)  # annulée : chaque élément du décor fera son propre son
for d in sys.argv[1:]:
    for f in sorted(glob.glob(d + '/**/*.wav', recursive=True)):
        name = os.path.basename(f)[:-4]
        if name.startswith(ECARTES): continue
        if name in BOUCLES:
            k, ch = BOUCLES[name]; x = dec(f, ch); name = 'loop_' + k; loop = True
        else:
            x = dec(f, 1); on = np.nonzero(np.abs(x) > 64)[0]; x = x[max(on[0] - 16, 0):]; loop = False; ch = 1
        b = name.encode()
        if loop: data, fl = x.tobytes(), 1   # les boucles restent en PCM 16 bits : leur raccord doit être exact
        else: data, fl = subprocess.run([ADPCM], input=x.astype('<i2').tobytes(), capture_output=True, check=True).stdout, 2
        out.append(struct.pack('<B', len(b)) + b + struct.pack('<BBI', ch, fl, len(x)) + data); n += 1
# la liste des jeux de matières présents, pour le moteur (core/src/banque_sets.rs)
_jeux = sorted({e[1:1 + e[0]].decode().rsplit('_', 1)[0] for e in out[1:] if e[1:1 + e[0]].decode().startswith('mat_')}, key=lambda s: s.encode())
with open('core/src/banque_sets.rs', 'w') as f:
    f.write('//! Écrit par tools/make_bank.py : les jeux de sons de matières présents dans la banque (triés). Ne pas modifier à la main.\n')
    f.write('pub static JEUX: [&str; %d] = [\n%s];\n' % (len(_jeux), ''.join('    "%s",\n' % j for j in _jeux)))
    _tous = sorted({e[1:1 + e[0]].decode().rsplit('_', 1)[0] for e in out[1:] if not e[1:1 + e[0]].decode().startswith(('mat_', 'loop_'))}, key=lambda s: s.encode())
    f.write('/// Tous les autres jeux de sons brefs (créatures, combat, pouvoirs…).\npub static SONS: [&str; %d] = [\n%s];\n' % (len(_tous), ''.join('    "%s",\n' % j for j in _tous)))
open('game/assets/bank.bin', 'wb').write(b''.join(out)); print(n, 'sons,', os.path.getsize('game/assets/bank.bin') // 1024, 'Ko')
