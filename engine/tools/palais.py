#!/usr/bin/env python3
"""Le palais de l'Éternité, à partir de ses vrais blocs (le fichier `palais.json` qu'écrit
`cargo run --release --example palais_donnees`, dans engine/core).

    python3 palais.py acces palais.json [--prisme]  # peut-on aller à pied de l'entrée à chaque salle ? (--prisme : passage du trône ouvert)
    python3 palais.py plans palais.json dossier/    # un plan coté par niveau (PNG), vu de dessus, une case = un bloc
    python3 palais.py blocs palais.json             # la liste des blocs (et leur nombre)
    python3 palais.py lumiere palais.json           # la lumière des lanternes, salle par salle
    python3 palais.py coupe palais.json f.png [w]   # une coupe (tout ce qui est au sud de w retiré), vue du sud

« À pied » : on tient debout dans une case libre (deux cases de haut) posée sur un bloc solide ; on passe à la case
voisine au même niveau, on monte d'un bloc (une marche, un saut), on descend de quatre au plus ; dans une échelle on
monte et on descend. Une salle est atteinte si l'on peut se tenir dans sa boîte.
"""
import json, sys
from collections import deque

def charger(p):
    d = json.load(open(p))
    (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]
    nu, nw, nv = u1 - u0 + 1, w1 - w0 + 1, v1 - v0 + 1
    vol = d["volume"]; noms = d["noms"]; sol = d["solides"]
    def b(u, v, w):
        if not (u0 <= u <= u1 and w0 <= w <= w1 and v0 <= v <= v1): return 0
        return vol[((v - v0) * nw + (w - w0)) * nu + (u - u0)]
    return d, b, noms, sol

# les salles qu'on ne doit pas atteindre à pied (le sanctuaire du Prisme : il ne s'ouvre qu'à la fin de la quête principale)
FERMEES = {"Sanctuaire du Prisme des Mondes"}

def acces(p, ouvert=False):
    d, b0, noms, sol = charger(p)
    # --prisme : le passage derrière le trône ouvert (le trône et le bloc de bronze dessous retirés), comme à la fin de la quête
    b = (lambda u, v, w: 0 if ouvert and (u, w) == (0, 3) and v in (5, 6) else b0(u, v, w))
    (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]
    echelle = {i for i, n in enumerate(noms) if n.startswith("ladder")}
    libre = lambda u, v, w: not sol[b(u, v, w)]
    def debout(u, v, w):
        if not (libre(u, v, w) and libre(u, v + 1, w)): return False
        return sol[b(u, v - 1, w)] or b(u, v, w) in echelle or b(u, v - 1, w) in echelle
    depart = (0, 0, 74)
    if not debout(*depart): print("l'entrée n'est pas praticable :", depart, noms[b(0, -1, 74)]); return 1
    vu = {depart}; q = deque([depart])
    while q:
        u, v, w = q.popleft()
        nxt = []
        for du, dw in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            a, c = u + du, w + dw
            if debout(a, v, c): nxt.append((a, v, c))
            elif libre(u, v + 2, w) and debout(a, v + 1, c): nxt.append((a, v + 1, c))
            else:
                for k in range(1, 5):
                    if not libre(a, v - k + 1, c): break
                    if debout(a, v - k, c): nxt.append((a, v - k, c)); break
        if b(u, v, w) in echelle or b(u, v - 1, w) in echelle:
            for dv in (1, -1):
                if debout(u, v + dv, w) or (b(u, v + dv, w) in echelle and libre(u, v + dv + 1, w)): nxt.append((u, v + dv, w))
        for n in nxt:
            if n not in vu and u0 <= n[0] <= u1 and w0 <= n[2] <= w1 and v0 < n[1] < v1: vu.add(n); q.append(n)
    ok, ko = [], []
    for s in d["salles"]:
        a0, c0, a1, c1, b0, b1 = s["b"]
        n = sum(1 for (u, v, w) in vu if a0 <= u <= a1 and c0 <= w <= c1 and b0 <= v <= b1)
        (ok if n else ko).append((s["niveau"], s["nom"], n))
    print(f"{len(vu)} cases où l'on tient debout, depuis le bas du grand escalier")
    for niv, nom, n in sorted(ok): print(f"  atteinte  niveau {niv:>2}  {nom}  ({n} cases)")
    for niv, nom, n in sorted(ko): print(f"  {'fermée (voulu)' if nom in FERMEES else 'FERMÉE'}    niveau {niv:>2}  {nom}")
    return 0 if all(nom in FERMEES for _, nom, _ in ko) else 2

COUL = [("air", (238, 234, 222)), ("water", (90, 150, 220)), ("grass", (110, 170, 80)), ("leaves", (80, 140, 70)), ("flower", (220, 120, 170)),
        ("glass", (150, 210, 230)), ("crystal", (60, 200, 220)), ("light_beam", (120, 230, 240)), ("gold", (215, 175, 60)), ("brass", (170, 120, 60)),
        ("carpet", (60, 80, 170)), ("rug", (150, 60, 50)), ("wool", (90, 90, 170)), ("banner", (60, 70, 160)), ("bookshelf", (120, 80, 50)), ("planks", (110, 75, 45)),
        ("table", (150, 110, 70)), ("chair", (150, 110, 70)), ("bench", (150, 110, 70)), ("bed", (180, 60, 60)), ("wardrobe", (110, 70, 40)), ("chest", (170, 120, 50)),
        ("stairs", (190, 185, 175)), ("ladder", (160, 120, 70)), ("trapdoor", (140, 100, 60)), ("lattice", (120, 130, 140)), ("iron_bars", (110, 110, 120)),
        ("obsidian", (40, 30, 60)), ("marble_black", (45, 45, 50)), ("basalt", (60, 60, 65)), ("rune", (40, 160, 180)),
        ("column", (230, 225, 210)), ("balustrade", (200, 195, 180)), ("statue", (200, 200, 205)), ("stone_bricks", (130, 130, 130)), ("polished_stone", (205, 200, 190)),
        ("marble", (120, 118, 112)), ("carved", (150, 140, 120)), ("", (170, 150, 120))]
def couleur(n):
    for k, c in COUL:
        if k in n: return c
    return COUL[-1][1]

NIVEAUX = [(-2, "Sous-sol 2 : sanctuaire du Prisme", -21), (-1, "Sous-sol 1 : services", -4), (0, "Rez-de-chaussée", 3), (1, "Premier étage", 14), (2, "Deuxième étage", 24), (3, "Toits et terrasses", 33)]

def plans(p, dossier):
    from PIL import Image, ImageDraw, ImageFont
    import os
    os.makedirs(dossier, exist_ok=True)
    d, b, noms, sol = charger(p)
    (u0, u1), (w0, w1), _ = d["u"], d["w"], d["v"]
    S, M = 9, 60
    try: f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11); fg = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 18)
    except Exception: f = fg = ImageFont.load_default()
    faits = []
    for niv, titre, v in NIVEAUX:
        W, H = (u1 - u0 + 1) * S + 2 * M, (w1 - w0 + 1) * S + 2 * M + 30
        im = Image.new("RGB", (W, H), (250, 248, 242)); dr = ImageDraw.Draw(im)
        for w in range(w0, w1 + 1):
            for u in range(u0, u1 + 1):
                # ce qu'on voit d'en haut à hauteur d'homme : la case des pieds, sinon celle de la tête, sinon le sol (plus pâle)
                k = b(u, v, w) or b(u, v + 1, w)
                if k: c = couleur(noms[k]); c = tuple(int(x * 0.55) for x in c) if sol[k] and ("marble" in noms[k] or "carved" in noms[k] or "stone_bricks" == noms[k]) else c
                else: g = b(u, v - 1, w); c = tuple(int(255 - (255 - x) * 0.35) for x in couleur(noms[g])) if g else (255, 255, 255)
                x, y = M + (u - u0) * S, M + 30 + (w - w0) * S
                dr.rectangle([x, y, x + S - 1, y + S - 1], fill=c)
        for u in range(u0, u1 + 2):
            x = M + (u - u0) * S; dr.line([x, M + 30, x, M + 30 + (w1 - w0 + 1) * S], fill=(225, 222, 215) if u % 5 else (190, 186, 178))
        for w in range(w0, w1 + 2):
            y = M + 30 + (w - w0) * S; dr.line([M, y, M + (u1 - u0 + 1) * S, y], fill=(225, 222, 215) if w % 5 else (190, 186, 178))
        for u in range(u0, u1 + 1, 10): dr.text((M + (u - u0) * S, M + 14), f"u{u}", fill=(90, 90, 90), font=f)
        for w in range(w0, w1 + 1, 10): dr.text((4, M + 30 + (w - w0) * S), f"w{w}", fill=(90, 90, 90), font=f)
        for s in d["salles"]:
            if s["niveau"] != niv and not (niv == 0 and s["niveau"] == 0): continue
            a0, c0, a1, c1, b0, b1 = s["b"]
            x0, y0 = M + (a0 - u0) * S, M + 30 + (c0 - w0) * S; x1, y1 = M + (a1 - u0 + 1) * S, M + 30 + (c1 - w0 + 1) * S
            dr.rectangle([x0, y0, x1, y1], outline=(200, 40, 40), width=1)
            t = f"{s['nom']}\n{a1 - a0 + 1} × {c1 - c0 + 1} × {b1 - b0 + 1}"
            dr.multiline_text((x0 + 3, y0 + 2), t, fill=(150, 20, 20), font=f)
        dr.text((M, 8), f"Palais de l'Éternité — {titre} — coupe à v = {v}, une case = un bloc, nord en haut", fill=(20, 20, 60), font=fg)
        nom = os.path.join(dossier, f"plan_{niv + 2}_{titre.split(' :')[0].lower().replace(' ', '_').replace('é', 'e').replace('è', 'e')}.png")
        im.save(nom); faits.append(nom)
    print("\n".join(faits))

def blocs(p):
    d, b, noms, sol = charger(p)
    from collections import Counter
    c = Counter(d["volume"]); tot = sum(n for k, n in c.items() if k)
    print(f"{tot} blocs (hors air), {len([k for k in c if k])} sortes")
    for k, n in c.most_common():
        if k: print(f"{n:8d}  {noms[k]}")

def coupe(p, fichier, cut=40):
    """Une coupe : on regarde le palais depuis le sud, tout ce qui est au sud de `cut` retiré, chaque case montrant le
    premier bloc rencontré en allant vers le nord."""
    from PIL import Image, ImageDraw, ImageFont
    d, b, noms, sol = charger(p)
    (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]
    S = 7; W, H = (u1 - u0 + 1) * S, (v1 - v0 + 1) * S
    im = Image.new("RGB", (W, H + 30), (250, 248, 242)); dr = ImageDraw.Draw(im)
    for v in range(v0, v1 + 1):
        for u in range(u0, u1 + 1):
            c = (235, 242, 250)
            for w in range(cut, w0 - 1, -1):
                k = b(u, v, w)
                if k: c = couleur(noms[k]); sh = 1.0 - (cut - w) / 90; c = tuple(int(x * sh) for x in c); break
            x, y = (u - u0) * S, 30 + (v1 - v) * S; dr.rectangle([x, y, x + S - 1, y + S - 1], fill=c)
    try: fg = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 16)
    except Exception: fg = ImageFont.load_default()
    dr.text((8, 6), f"Palais de l'Éternité — coupe en w = {cut} (tout ce qui est au sud retiré), vue du sud", fill=(20, 20, 60), font=fg)
    im.save(fichier); print(fichier)

def lumiere(p):
    """La lumière à hauteur des yeux, salle par salle, comme le jeu la calcule : chaque bloc lumineux éclaire à son niveau
    (14 pour une lanterne), le ciel à 15 tout droit vers le bas jusqu'au premier bloc opaque (le verre plein en est un, pas
    les vitres en arc), et la lumière perd un niveau par bloc traversé (six voisins). Pour la nuit (les lanternes seules) et
    le jour (le plus fort des deux) : la moyenne, et la part des cases où l'on tient debout qui sont sous le niveau 6."""
    d, b, noms, sol = charger(p)
    op = d["opaques"]; em = d["lumieres"]
    (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]
    nu, nw, nv = u1 - u0 + 1, w1 - w0 + 1, v1 - v0 + 1
    vol = d["volume"]
    def propage(L, niv):
      for l in range(15, 1, -1):
        for i in niv[l]:
            if L[i] != l: continue
            x = i % nu; z = (i // nu) % nw; y = i // (nu * nw)
            for dx, dz, dy in ((1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)):
                a, c, e = x + dx, z + dz, y + dy
                if not (0 <= a < nu and 0 <= c < nw and 0 <= e < nv): continue
                j = (e * nw + c) * nu + a
                if op[vol[j]] or L[j] >= l - 1: continue
                L[j] = l - 1; niv[l - 1].append(j)
    # les lanternes
    L = bytearray(len(vol)); niv = [[] for _ in range(16)]
    for i, k in enumerate(vol):
        if em[k]: L[i] = em[k]; niv[em[k]].append(i)
    propage(L, niv)
    # le jour : 15 tout droit depuis le ciel jusqu'au premier bloc opaque, puis la même diffusion
    J = bytearray(len(vol)); nj = [[] for _ in range(16)]
    for z in range(nw):
        for x in range(nu):
            for y in range(nv - 1, -1, -1):
                i = (y * nw + z) * nu + x
                if op[vol[i]]: break
                J[i] = 15; nj[15].append(i)
    propage(J, nj)
    jour = [max(a, c) for a, c in zip(L, J)]
    print(f"{'salle':48} nuit  sous 6   jour  sous 6")
    for s in d["salles"]:
        a0, c0, a1, c1, b0, b1 = s["b"]; vals = []; valj = []
        for v in range(b0, b1 + 1):
            for w in range(c0, c1 + 1):
                for u in range(a0, a1 + 1):
                    k = b(u, v, w); kb = b(u, v - 1, w)
                    if not sol[k] and sol[kb] and not sol[b(u, v + 1, w)]: i = ((v + 1 - v0) * nw + (w - w0)) * nu + (u - u0); vals.append(L[i]); valj.append(jour[i])
        f = lambda t: f"{sum(t) / len(t):5.1f} {100 * sum(1 for x in t if x < 6) / len(t):5.0f} %"
        if vals: print(f"{s['nom'][:48]:48} {f(vals)}  {f(valj)}")

if __name__ == "__main__":
    c = sys.argv[1]
    if c == "acces": sys.exit(acces(sys.argv[2], "--prisme" in sys.argv))
    if c == "plans": plans(sys.argv[2], sys.argv[3])
    if c == "blocs": blocs(sys.argv[2])
    if c == "lumiere": lumiere(sys.argv[2])
    if c == "coupe": coupe(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 40)
