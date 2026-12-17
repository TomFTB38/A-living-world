#!/usr/bin/env python3
"""Vérifier et montrer un patron de la capitale d'Aethéria tel qu'il est bâti dans le jeu, à partir de ses vrais blocs
(le fichier `patron_<id><variante>.json` qu'écrit `cargo run --release --example patron_donnees -- <k>`).

    python3 patron.py verifie patron_B12A.json          # dimensions, parties flottantes, accès à pied (sortie : 0 si tout va)
    python3 patron.py vues patron_B12A.json dossier/    # vue isométrique, éclaté par étage (toit retiré), plans par étage

Repère : u (ouest → est), w (nord → sud, la façade principale au sud), v (hauteur, v = 0 au ras du sol).
« À pied » : comme palais.py (deux cases libres de haut, un bloc solide dessous, une marche d'un bloc, quatre de chute,
les échelles) ; les portes s'ouvrent : on les traverse.
"""
import json, sys, os
from collections import deque

def charger(p):
    d = json.load(open(p)); (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]; nu, nw = u1 - u0 + 1, w1 - w0 + 1
    vol, noms = d["volume"], d["noms"]
    def b(u, v, w):
        if not (u0 <= u <= u1 and w0 <= w <= w1 and v0 <= v <= v1): return 0
        return vol[((v - v0) * nw + (w - w0)) * nu + (u - u0)]
    return d, b

def verifie(p):
    d, b = charger(p); noms, sol = d["noms"], d["solides"]; L, P, H = d["dims"]; (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]
    ok = True; nom = f'{d["id"]}-{d["variante"]}'
    # 1. les dimensions : la boîte des blocs posés au-dessus du sol
    pts = [(u, v, w) for v in range(0, v1 + 1) for w in range(w0, w1 + 1) for u in range(u0, u1 + 1) if b(u, v, w)]
    bu = (min(x[0] for x in pts), max(x[0] for x in pts)); bw = (min(x[2] for x in pts), max(x[2] for x in pts)); bv = max(x[1] for x in pts)
    dims = (bu[1] - bu[0] + 1, bw[1] - bw[0] + 1, bv)
    hors = [x for x in pts if not (0 <= x[0] < L and 0 <= x[2] < P and x[1] <= H)]
    print(f"{nom} : emprise bâtie {dims[0]} × {dims[1]}, hauteur {dims[2]} (catalogue {L} × {P} × {H})")
    if hors: print(f"  hors des dimensions : {len(hors)} blocs, par exemple " + ", ".join(f"{noms[b(*x)]} {x}" for x in hors[:6])); ok = ok and all(noms[b(*x)] == "chimney_pot" for x in hors)
    # 2. rien ne flotte : chaque bloc posé tient au sol (v = -1) par une chaîne de blocs voisins
    tenu = set(); q = deque()
    for (u, v, w) in pts:
        if v == 0 and b(u, -1, w): tenu.add((u, v, w)); q.append((u, v, w))
    sp = set(pts)
    while q:
        u, v, w = q.popleft()
        for du, dv, dw in ((1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)):
            n = (u + du, v + dv, w + dw)
            if n in sp and n not in tenu: tenu.add(n); q.append(n)
    flott = [x for x in pts if x not in tenu]
    print(f"  parties flottantes : {len(flott)}" + ("" if not flott else " : " + ", ".join(f"{noms[b(*x)]} {x}" for x in flott[:8]))); ok = ok and not flott
    # 3. l'accès à pied, depuis la rue devant la façade
    passe = lambda k: not sol[k] or noms[k].startswith("door")
    ech = {i for i, n in enumerate(noms) if n.startswith("ladder")}
    def debout(u, v, w):
        if not (passe(b(u, v, w)) and passe(b(u, v + 1, w))): return False
        k = b(u, v - 1, w); return (sol[k] and not noms[k].startswith("door")) or b(u, v, w) in ech or k in ech
    dep = (L // 2, 0, P + 2); vu = {dep}; q = deque([dep])
    while q:
        u, v, w = q.popleft(); nx = []
        for du, dw in ((1,0),(-1,0),(0,1),(0,-1)):
            a, c = u + du, w + dw
            if debout(a, v, c): nx.append((a, v, c))
            elif passe(b(u, v + 2, w)) and debout(a, v + 1, c): nx.append((a, v + 1, c))
            else:
                for k in range(1, 5):
                    if not passe(b(a, v - k + 1, c)): break
                    if debout(a, v - k, c): nx.append((a, v - k, c)); break
        if b(u, v, w) in ech or b(u, v - 1, w) in ech:
            for dv in (1, -1):
                if debout(u, v + dv, w): nx.append((u, v + dv, w))
        for n in nx:
            if n not in vu and u0 <= n[0] <= u1 and w0 <= n[2] <= w1 and v0 < n[1] < v1: vu.add(n); q.append(n)
    # les cases intérieures où l'on pourrait se tenir (sous un toit, dans l'emprise) : toutes atteintes ?
    op = d["opaques"]; meuble = {i for i, n in enumerate(noms) if n in ("bookshelf", "crate") or "leaves" in n}
    plancher = lambda u, v, w: op[b(u, v - 1, w)] and b(u, v - 1, w) not in meuble
    dedans = [(u, v, w) for v in range(1, v1) for w in range(0, P) for u in range(0, L) if debout(u, v, w) and plancher(u, v, w) and any(b(u, y, w) for y in range(v + 2, v1 + 1))]
    manque = [x for x in dedans if x not in vu]
    niveaux = sorted({x[1] for x in vu if 0 <= x[0] < L and 0 <= x[2] < P})
    print(f"  accès à pied : {len(dedans) - len(manque)} / {len(dedans)} cases intérieures atteintes ; niveaux où l'on marche : {niveaux}")
    if manque:
        par = {}
        for x in manque: par[x[1]] = par.get(x[1], 0) + 1
        print("  cases intérieures non atteintes : " + ", ".join(str(x) for x in manque[:10]) + " ; par couche : " + ", ".join(f"v{k} : {n}" for k, n in sorted(par.items()))); ok = False
    toit = [x for x in vu if 0 <= x[0] < L and 0 <= x[2] < P and x[1] >= H - 1 and plancher(*x)]
    print(f"  toit ou terrasse atteint à pied : {'oui (v = ' + str(max(x[1] for x in toit)) + ')' if toit else 'non'}")
    return ok

COUL = [("roof_tiles_blue", (52, 72, 150)), ("roof_tiles_violet", (110, 60, 140)), ("roof_tiles_teal", (40, 120, 120)), ("roof_tiles", (170, 70, 50)),
        ("window", (150, 200, 225)), ("door", (110, 70, 40)), ("shutter_blue", (40, 80, 160)), ("shutter_green", (50, 115, 65)), ("shutter_red", (160, 40, 30)),
        ("awning_violet", (120, 60, 160)), ("awning_green", (60, 130, 60)), ("awning_blue", (50, 90, 170)), ("awning_red", (180, 50, 40)),
        ("banner_violet", (110, 50, 150)), ("banner_blue", (40, 70, 160)), ("banner_green", (50, 120, 60)), ("carpet_violet", (130, 70, 160)), ("carpet_blue", (60, 90, 170)), ("carpet_red", (170, 50, 50)),
        ("lantern", (250, 210, 110)), ("vine", (80, 140, 60)), ("wisteria", (180, 130, 220)), ("leaves", (80, 140, 60)), ("fern", (70, 130, 60)), ("flower", (210, 120, 170)),
        ("ashlar", (140, 135, 150)), ("stone_bricks_dark", (85, 85, 95)), ("stone_bricks", (130, 130, 135)), ("polished_stone", (195, 192, 185)), ("terracotta", (190, 110, 80)),
        ("limestone_masonry", (225, 210, 180)), ("limestone", (238, 228, 205)), ("sandstone", (225, 195, 140)), ("marble", (240, 238, 232)), ("aether_carved", (230, 215, 185)),
        ("planks_dark", (90, 60, 35)), ("planks", (170, 120, 70)), ("ochre_sandstone", (205, 150, 70)), ("oak", (140, 100, 60)), ("plaster", (235, 225, 205)), ("bookshelf", (130, 85, 50)), ("bed", (60, 80, 170)),
        ("table", (150, 105, 60)), ("chair", (150, 105, 60)), ("chest", (170, 120, 50)), ("barrel", (140, 95, 50)), ("crate", (170, 130, 80)), ("furnace", (100, 100, 105)), ("crystal", (90, 210, 230)),
        ("", (180, 160, 130))]
def couleur(n):
    for k, c in COUL:
        if k in n: return c
    return COUL[-1][1]

def iso(d, b, fichier, vmax=None, titre=""):
    """Une vue isométrique (depuis le sud-ouest, comme la vue avant des planches), en cubes ; `vmax` coupe au-dessus."""
    from PIL import Image, ImageDraw, ImageFont
    noms = d["noms"]; (u0, u1), (w0, w1), (v0, v1) = d["u"], d["w"], d["v"]; S = 14
    def proj(u, v, w): return (int((u - w) * S * 0.87), int((u + w) * S * 0.5 - v * S))
    L, P, _ = d["dims"]; cubes = [(u, v, w) for v in range(-1, (vmax if vmax is not None else v1) + 1) for w in range(-1, P + 1) for u in range(-1, L + 1) if b(u, v, w) and noms[b(u, v, w)] != "air"]
    xs = [proj(*c)[0] for c in cubes]; ys = [proj(*c)[1] for c in cubes]; ox, oy = -min(xs) + 2 * S, -min(ys) + 3 * S
    im = Image.new("RGB", (max(xs) - min(xs) + 4 * S, max(ys) - min(ys) + 6 * S), (247, 243, 232)); dr = ImageDraw.Draw(im)
    # le peintre : du fond (nord-est) vers l'avant (sud-ouest), de bas en haut
    for (u, v, w) in sorted(cubes, key=lambda c: (c[0] + c[2], c[1], c[2])):
        k = b(u, v, w); c = couleur(noms[k]); x, y = proj(u, v, w); x += ox; y += oy; a, h = S * 0.87, S * 0.5
        top = [(x, y - h), (x + a, y), (x, y + h), (x - a, y)]; gauche = [(x - a, y), (x, y + h), (x, y + h + S), (x - a, y + S)]; droite = [(x, y + h), (x + a, y), (x + a, y + S), (x, y + h + S)]
        f = lambda c, k: tuple(int(t * k) for t in c)
        if not b(u, v + 1, w) or vmax is not None and v == vmax: dr.polygon(top, fill=f(c, 1.0), outline=f(c, 0.8))
        if not b(u, v, w + 1): dr.polygon(gauche, fill=f(c, 0.82), outline=f(c, 0.65))
        if not b(u - 1, v, w) or True: dr.polygon(droite, fill=f(c, 0.66), outline=f(c, 0.52))
    try: fg = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 15)
    except Exception: fg = ImageFont.load_default()
    dr.text((8, 6), titre, fill=(30, 30, 70), font=fg); im.save(fichier); return fichier

def vues(p, dossier):
    os.makedirs(dossier, exist_ok=True); d, b = charger(p); nom = f'{d["id"]}{d["variante"]}'; L, P, H = d["dims"]; out = []
    out.append(iso(d, b, os.path.join(dossier, f"{nom}_iso.png"), None, f'{d["id"]} variante {d["variante"]} — vue isométrique (blocs du jeu)'))
    # l'éclaté : chaque niveau où l'on marche, coupé à hauteur d'homme (toit et étages supérieurs retirés)
    sol = d["solides"]; niveaux = []
    for v in range(1, H):
        n = sum(1 for w in range(P) for u in range(L) if not sol[b(u, v, w)] and sol[b(u, v - 1, w)] and b(u, v - 1, w) and any(b(u, y, w) for y in range(v + 2, H + 2)))
        if n >= 6 and (not niveaux or v - niveaux[-1] >= 3): niveaux.append(v)
    for i, v in enumerate(niveaux): out.append(iso(d, b, os.path.join(dossier, f"{nom}_niveau{i + 1}.png"), v + 1, f'{d["id"]} {d["variante"]} — niveau {i + 1} (coupé à v = {v + 1}, toit retiré)'))
    print("\n".join(out))

if __name__ == "__main__":
    c = sys.argv[1]
    if c == "verifie": sys.exit(0 if all([verifie(f) for f in sys.argv[2:]]) else 1)
    if c == "vues": vues(sys.argv[2], sys.argv[3])
