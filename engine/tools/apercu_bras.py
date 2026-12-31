# Peint l'aperçu du bras (voir core/examples/apercu_bras.rs) : quads projetés, du plus loin au plus proche.
import sys
from PIL import Image, ImageDraw
W, H = 640, 360
im = Image.new('RGB', (W, H), (150, 185, 220)); d = ImageDraw.Draw(im)
q = []
for l in open(sys.argv[1]):
    v = l.split(); pts = [(float(v[i*3]), float(v[i*3+1]), float(v[i*3+2])) for i in range(4)]; c = tuple(int(x) for x in v[12:15])
    q.append((sum(p[2] for p in pts) / 4, [((p[0] * 0.5 + 0.5) * W, (0.5 - p[1] * 0.5) * H) for p in pts], c))
for _, p, c in sorted(q, key=lambda t: -t[0]): d.polygon(p, fill=c)
d.line([(W/2-6, H/2), (W/2+6, H/2)], fill=(255,255,255)); d.line([(W/2, H/2-6), (W/2, H/2+6)], fill=(255,255,255))
d.text((6, 6), sys.argv[3] if len(sys.argv) > 3 else '', fill=(0, 0, 0)); im.save(sys.argv[2])
