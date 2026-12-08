# Les morceaux qui ne touchent pas le sol, dans un morceau d'Aethéria vu par `vue_aetheria` (engine/core/examples) :
#   cd engine/core && cargo run --release --example vue_aetheria -- x0 z0 taille && python3 ../tools/flottants.py vue.txt x0 z0
# Chaque composante connexe (6-voisins) de blocs non vides, hors la plus grande (l'île), est listée si elle contient autre
# chose que de la nature (rochers et mottes flottants des anomalies). L'eau compte comme du vide : un morceau posé sur l'eau
# ou coupé par un bassin peut sortir à tort ; un toit en escalier (des laines qui ne se touchent que par l'arête) aussi.
import numpy as np, sys
from scipy import ndimage
from collections import Counter
L=open(sys.argv[1]).read().split('\n'); n,ch=map(int,L[0].split()); names=L[1].split()
vol=np.array([list(map(int,L[2+y].split())) for y in range(ch)],dtype=np.int32).reshape(ch,n,n)
x0,z0=int(sys.argv[2]),int(sys.argv[3])
vide={i for i,nm in enumerate(names) if nm=='air' or nm.startswith('water')}
solid=~np.isin(vol,list(vide))
lab,k=ndimage.label(solid)
sizes=ndimage.sum(solid,lab,range(1,k+1))
main=1+int(np.argmax(sizes))
naturel={'marble_black','grass','dirt','marble','mossy_stone','polished_stone','tall_grass','feather_grass','daisy','fern','glow_vine','crystal_blue_point_down_2','birch_log','birch_leaves','cotton_grass','glow_moss','crystal_blue'}
objs=ndimage.find_objects(lab)
for i,sl in enumerate(objs):
    if i+1==main: continue
    m=(lab[sl]==i+1); ids=vol[sl][m]; c=Counter(names[j] for j in ids)
    batiment={nm:v for nm,v in c.items() if nm not in naturel}
    if sl[1].start==0 or sl[2].start==0 or sl[1].stop==n or sl[2].stop==n: continue
    y,z,x=[(s.start+s.stop-1)//2 for s in sl]
    tag='BÂTIMENT' if batiment else 'nature'
    batiment={a:b for a,b in batiment.items() if a!='lily_pad'}
    tag='BÂTIMENT' if batiment else 'nature'
    if batiment:
        print(f"{tag:9} u={x+x0:5} w={z+z0:5} y={y:3} taille={int(m.sum()):5} {dict(c.most_common(5))}")
