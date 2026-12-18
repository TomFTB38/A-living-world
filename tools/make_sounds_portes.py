#!/usr/bin/env python3
"""Sons des portes et des coffres, entièrement synthétisés (aucune prise extérieure) :
  creak_*  le gond qui grince (frottement collé-glissé : une suite d'à-coups qui excitent le bois et le fer) ;
  latch_*  le loquet de fer qui claque ;
  clunk_*  le battant ou le couvercle qui retombe dans son cadre (choc sourd du bois, sans résonance de caisse).
Usage : make_sounds_portes.py, puis engine/tools/make_bank.py (depuis engine/) pour refaire la banque."""
import os, subprocess
import numpy as np
from scipy.signal import lfilter
OUT = os.path.join(os.path.dirname(__file__), '..', 'assets', 'sounds'); SR = 44100

def write(name, x, br='96k'):
    x = np.clip(x, -1, 1)
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', '1', '-i', '-', '-c:a', 'libmp3lame', '-b:a', br, os.path.join(OUT, name + '.mp3')], input=x.astype(np.float32).tobytes(), check=True)

def fade(x, a=0.004, b=0.03):
    x = x.copy(); na, nb = int(a * SR), int(b * SR); x[:na] *= np.linspace(0, 1, na); x[-nb:] *= np.cos(np.linspace(0, np.pi / 2, nb)) ** 2; return x

def reson(x, f, q):
    """Résonateur à deux pôles (un mode du bois ou du fer)."""
    r = np.exp(-np.pi * f / q / SR); w = 2 * np.pi * f / SR
    return lfilter([1 - r], [1, -2 * r * np.cos(w), r * r], x)

def modes(x, table):
    return sum(g * reson(x, f, q) for f, q, g in table)

WOOD = [(410, 9, 1.0), (780, 12, .8), (1240, 14, .55), (1930, 18, .35), (2870, 22, .2)]
IRON = [(1650, 60, .5), (2480, 80, .45), (3720, 90, .35), (5300, 110, .2)]

def creak(dur, f0, f1, f2, seed, rough=.35, iron=.55):
    """Grincement : la fréquence des à-coups monte puis retombe avec le geste ; ils arrivent par paquets irréguliers."""
    rng = np.random.default_rng(seed); n = int(dur * SR); t = np.linspace(0, 1, n)
    f = np.where(t < .5, f0 + (f1 - f0) * np.sin(t / .5 * np.pi / 2), f1 + (f2 - f1) * np.clip((t - .5) / .5, 0, 1) ** 1.3)
    f = f * (1 + .06 * np.sin(2 * np.pi * (3 + rng.random() * 3) * t * dur + rng.random() * 6) + .03 * rng.standard_normal(n).cumsum() / np.sqrt(n))
    ph = np.cumsum(f / SR); k = np.nonzero(np.diff(np.floor(ph)) > 0)[0]
    d = np.zeros(n); amp = np.exp(rough * rng.standard_normal(len(k)))
    gate = .55 + .45 * np.sin(2 * np.pi * (5 + 4 * rng.random()) * t * dur + rng.random() * 6) ** 2  # collé, glissé, collé...
    d[k] = amp * gate[k]
    y = modes(d, WOOD) + iron * modes(d, IRON)
    env = np.minimum(1, t / .06) * np.minimum(1, (1 - t) / .18)
    y = y * env; a = np.exp(-2 * np.pi * 3800 / SR); y = lfilter([1 - a], [1, -a], lfilter([1 - a], [1, -a], y))  # sans l'aigu qui siffle
    return fade(y / np.abs(y).max() * .62)

def latch(seed, f=1.0):
    """Deux clics de fer : la clenche qui se soulève, puis retombe dans son mentonnet."""
    rng = np.random.default_rng(seed); n = int(.16 * SR); d = np.zeros(n)
    for at, a in [(0.0, 1.0), (0.028 + 0.01 * rng.random(), .55)]:
        i = int(at * SR); m = int(.0025 * SR); d[i:i + m] += a * rng.standard_normal(m) * np.exp(-np.arange(m) / (m / 3))
    y = modes(d, [(c * f, q, g) for c, q, g in [(2350, 45, 1), (3900, 55, .8), (6100, 70, .5), (1180, 25, .35)]])
    return fade(y / np.abs(y).max() * .55, .001, .02)

def clunk(seed, low=95, body=1.0):
    """Le battant qui se plaque contre le cadre : choc sourd, bref, un peu de bois."""
    rng = np.random.default_rng(seed); n = int(.35 * SR); t = np.arange(n) / SR
    thump = np.sin(2 * np.pi * (low * (1 + .5 * np.exp(-t / .012))) * t) * np.exp(-t / .055)
    m = int(.004 * SR); d = np.zeros(n); d[:m] = rng.standard_normal(m) * np.exp(-np.arange(m) / (m / 4))
    wood = modes(d, [(f * body, q, g) for f, q, g in WOOD])
    y = .9 * thump + .7 * wood / np.abs(wood).max() * np.exp(-t / .04); a = np.exp(-2 * np.pi * 2500 / SR); y = lfilter([1 - a], [1, -a], y)
    return fade(y / np.abs(y).max() * .7, .001, .05)

write('creak_0', creak(.62, 210, 430, 300, 1))
write('creak_1', creak(.5, 260, 520, 380, 2, rough=.45))
write('creak_2', creak(.75, 170, 360, 240, 3, iron=.8))
write('latch_0', latch(11)); write('latch_1', latch(12, 1.08))
write('clunk_0', clunk(21)); write('clunk_1', clunk(22, 110, 1.1))
print('sons des portes écrits dans', os.path.normpath(OUT))
