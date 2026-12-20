"""Phase 2 : les banques des 78 autres matières. Une recette par matière (couches : prise réelle, corps modal, grain, choc sourd,
résonance), une manière de casser par famille. Chaque matière a son propre tirage : en refaire une ne change pas les autres."""
import sys, os, json; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from synth import *
import proto_materiaux as P
from proto_materiaux import pick, GRASS, LEAF, SOFT, STONE, ROCK, CRUMB, GRAV, SAND, PLANK, WOOD, WOODL, KNOCK, METAL, CRACK, CHOP, GLASS
def pick(L): return L if isinstance(L,np.ndarray) else L[rng.integers(len(L))]   # une prise seule, ou une au hasard dans la liste
PLANKDRY=recs('plankdry'); SPLASH=recs('splash'); PUFF=recs('puff')
def L(src,r=(1,1),lpf=None,hpf=None,g=1.0): return ('rec',src,r,lpf,hpf,g)
def B(f0,ratios,t60,g,amps=None): return ('body',f0,ratios,t60,g,amps)
def G(src,cnt,hpf,g,pitch=(0.9,1.2),glen=(0.005,0.03),spread=0.05,lpf=None): return ('grit',src,cnt,hpf,g,pitch,glen,spread,lpf)
def TH(lpf,g): return ('thud',lpf,g)
def RG(freqs,t60,g): return ('ring',freqs,t60,g)
def SQ(g): return ('squish',g)
def CR(rate,g): return ('creak',rate,g)
def HISS(g): return ('hiss',g)
def couche(c,k,n):
    t=c[0]
    if t=='rec':
        _,src,r,lpf,hpf,g=c; x=resample(pick(src),rng.uniform(*r))
        if lpf: x=lp(x,lpf)
        if hpf: x=hp(x,hpf)
        return x*g*(0.55+0.4*k)
    if t=='body':
        _,f0,ratios,t60,g,amps=c; f=rng.uniform(*f0); t60=t60 if isinstance(t60,list) else [t60*(0.85**i) for i in range(len(ratios))]
        amps=amps or [0.6**i for i in range(len(ratios))]
        return modal([f*q for q in ratios],t60,amps,max(t60)*1.6+0.05,spread=0.01)*g*k
    if t=='grit':
        _,src,cnt,hpf,g,pitch,glen,spread,lpf=c; x=grains(hp(pick(src),hpf) if hpf else pick(src),n,max(1,int(cnt*(0.6+0.4*k))),glen,g*k,spread=spread,pitch=pitch)
        return lp(x,lpf) if lpf else x
    if t=='thud': return lp(burst(0.04,c[1]*2),c[1])*c[2]*k
    if t=='ring':
        _,fs,t60,g=c; b=rng.choice(fs); return modal([b,b*2.76,b*5.4],[t60,t60*0.6,t60*0.3],[1,0.35,0.12],t60*1.5)*g*k
    if t=='squish':
        m=int(0.12*SR); x=rng.standard_normal(m)*np.exp(-np.linspace(0,6,m)); return formant(x,[interp_curve([(0,900),(0.12,350)],m)],[250],[1])*c[1]*k*0.5
    if t=='creak': return P.creak(rng.uniform(0.08,0.16),c[1]*rng.uniform(0.8,1.2))*c[2]*k
    if t=='hiss': m=int(0.35*SR); return hp(rng.standard_normal(m),3000)*np.exp(-np.linspace(0,5,m))*c[1]*k
def contact(rec,k,n,lpf=None):
    o=np.zeros(n)
    for c in rec['c']: x=couche(c,k,n); o=mix(n,(o,0,1),(x,0,1))
    lpf=lpf or rec.get('lp')
    return lp(o,lpf) if lpf else o
# ——— les recettes : chaque matière a sa manière de sonner (familles du registre)
R={
'terre':dict(c=[L(SOFT,(0.8,1.0),1500),G(CRUMB,6,800,0.25),TH(220,0.6)],casse='terre',ref=-15),
'terre_seche':dict(c=[L(SOFT,(0.9,1.1),2500),G(CRUMB,10,1500,0.35),TH(250,0.4)],casse='terre',ref=-15),
'chemin':dict(c=[L(STONE,(0.72,0.8),2000,None,0.5),L(SOFT,(0.9,1.0),1200,None,0.5),G(GRAV,4,1500,0.2)],casse='terre',ref=-14),
'humus':dict(c=[L(SOFT,(0.72,0.8),900),G(LEAF,4,1500,0.1,(0.55,0.7)),TH(180,0.5),SQ(0.2)],casse='terre',ref=-17),
'argile':dict(c=[L(SOFT,(0.58,0.65),700,None,0.9),SQ(0.45),TH(160,0.4)],casse='mou',ref=-15),
'sable':dict(c=[L(SAND,(0.9,1.1),None,None,0.9),G(SAND,8,2000,0.3)],casse='terre',ref=-15),
'gravier':dict(c=[L(GRAV,(0.9,1.1),None,None,0.9),G(GRAV,12,1000,0.35)],casse='terre',ref=-12),
'neige':dict(c=[L(SAND,(0.58,0.65),3500,None,0.6),G(SAND,15,1200,0.3,(0.5,0.7)),L(SOFT,(0.9,1.0),500,None,0.4)],casse='terre',ref=-16),
'glace':dict(c=[L(STONE,(1.15,1.25),None,400,0.6),B((900,1100),[1,1.9,2.7,3.9],[0.25,0.2,0.15,0.1],0.2),TH(300,0.3)],casse='verre',ref=-11),
'roche_dure':dict(c=[L(STONE,(0.7,0.8),3000,None,0.8),B((140,170),[1,2.2,3.5],[0.08,0.06,0.04],0.3),TH(200,0.5)],casse='pierre',ref=-10),
'roche_tendre':dict(c=[L(STONE,(0.92,1.0),None,None,0.7),G(CRUMB,10,1500,0.35)],casse='pierre',ref=-12),
'ardoise':dict(c=[L(STONE,(1.1,1.2),None,300,0.6),B((600,700),[1,1.6,2.4],0.06,0.25)],casse='pierre',ref=-12),
'marbre':dict(c=[L(STONE,(1.0,1.08),None,200,0.8),B((300,340),[1,2.3,4.1],[0.12,0.09,0.06],0.3)],casse='pierre',ref=-10),
'dallage':dict(c=[L(STONE,(0.88,1.0),None,None,0.85),G(GRAV,3,2000,0.15)],casse='pierre',ref=-11),
'brique':dict(c=[L(KNOCK,(0.68,0.75),3000,None,0.5),L(STONE,(1.05,1.15),None,None,0.5),B((350,420),[1,1.9,2.8],0.05,0.25)],casse='pierre',ref=-11),
'tuiles':dict(c=[L(KNOCK,(0.95,1.05),None,None,0.5),B((700,850),[1,1.7,2.5],0.08,0.3),G(GRAV,3,3000,0.1)],casse='ceramique',ref=-12),
'platre':dict(c=[L(SOFT,(0.95,1.05),2500,None,0.7),G(CRUMB,8,2500,0.3)],casse='terre',ref=-14),
'minerai':dict(c=[L(STONE,(0.82,0.9),None,None,0.8),L(METAL,(0.95,1.05),6000,None,0.12),B((200,240),[1,2.1,3.3],0.06,0.25)],casse='pierre',ref=-10),
'cristal':dict(c=[L(STONE,(1.15,1.25),None,500,0.4),RG([1046.5,1174.7,1318.5,1568.0],1.2,0.35)],casse='cristal',ref=-11),
'corail':dict(c=[L(KNOCK,(1.25,1.35),None,400,0.4),G(CRUMB,8,2500,0.3)],casse='pierre',ref=-13),
'os':dict(c=[L(KNOCK,(1.35,1.45),None,600,0.5),G(WOODL,5,1500,0.25,(1.4,1.8),(0.01,0.03))],casse='os',ref=-13),
'magma':dict(c=[L(STONE,(0.68,0.75),None,None,0.6),HISS(0.15),TH(180,0.5)],casse='pierre',ref=-12),
'cuivre':dict(c=[L(METAL,(0.75,0.85),5000,None,0.5),B((180,220),[1,2.0,2.76,3.9,5.4],[0.9,0.7,0.5,0.4,0.3],0.18),TH(220,0.4)],casse='metal',ref=-12,lp=5000),
'or':dict(c=[L(METAL,(0.58,0.65),2500,None,0.5),B((120,150),[1,2.1,3.2],0.25,0.25),TH(200,0.5)],casse='metal',ref=-12),
'alliage':dict(c=[L(METAL,(0.85,0.95),5000,None,0.4),RG([523.25,587.3,659.3],0.9,0.12),B((260,300),[1,1.9,2.9],0.3,0.15)],casse='metal',ref=-12,lp=6000),
'cloche':dict(c=[TH(300,0.3),('bell',)],casse='metal',ref=-8),
'rondin':dict(c=[L(WOOD,(0.78,0.85),3000,None,0.8),B((130,160),[1,2.4,3.9],0.07,0.3),TH(200,0.4)],casse='bois',ref=-11),
'branche':dict(c=[L(CHOP,(1.25,1.4),None,500,0.6),G(CRACK,6,2000,0.2,(1.2,1.6))],casse='bois',ref=-14),
'bois_creux':dict(c=[L(KNOCK,(0.68,0.75),None,None,0.7),B((90,120),[1,1.5,2.2,3.1],[0.35,0.25,0.2,0.15],0.4)],casse='bois',ref=-11),
'charpente':dict(c=[L(WOOD,(0.62,0.68),2000,None,0.9),TH(160,0.8),B((80,100),[1,2.3],0.1,0.3)],casse='bois',ref=-10),
'bardeaux':dict(c=[L(PLANKDRY,(1.15,1.25),None,300,0.6),B((400,500),[1,1.8],0.05,0.2)],casse='bois',ref=-13),
'meuble':dict(c=[L(KNOCK,(0.82,0.9),None,None,0.6),L(WOOD,(0.95,1.05),None,None,0.3),B((160,200),[1,1.8,2.6],0.15,0.3)],casse='bois',ref=-12),
'porte':dict(c=[L(WOOD,(0.72,0.8),None,None,0.7),B((100,130),[1,1.7,2.5],0.2,0.35)],casse='bois',ref=-11),
'trappe':dict(c=[L(PLANK,(1.05,1.15),None,None,0.6),B((220,260),[1,1.8],0.1,0.25)],casse='bois',ref=-12),
'cloture':dict(c=[L(KNOCK,(1.15,1.25),None,None,0.6),B((300,380),[1,1.9],0.08,0.2)],casse='bois',ref=-13),
'echelle':dict(c=[L(KNOCK,(1.05,1.15),None,None,0.6),B((280,330),[1,1.9],0.07,0.2)],casse='bois',ref=-13),
'coffre':dict(c=[L(KNOCK,(0.78,0.85),None,None,0.6),B((120,150),[1,1.6,2.4],0.25,0.35),L(METAL,(0.65,0.75),3000,None,0.1)],casse='bois',ref=-11),
'livres':dict(c=[L(SOFT,(1.15,1.25),3000,None,0.6),G(LEAF,6,2000,0.25,(0.8,1.0))],casse='papier',ref=-15),
'paille':dict(c=[G(LEAF,18,1500,0.4,(0.7,1.0),(0.01,0.04),0.08),L(SOFT,(0.9,1.0),300,None,0.4)],casse='vegetal',ref=-16),
'feuilles':dict(c=[G(LEAF,10,700,0.45,(0.75,1.05),(0.03,0.08),0.12)],casse='vegetal',ref=-17,tr=dict(cnt=11,pitch=(0.7,1.0),hpf=600,len=0.35,glen=(0.04,0.1),lpf=7000)),
'aiguilles':dict(c=[G(LEAF,12,1500,0.45,(1.0,1.3),(0.02,0.05),0.1)],casse='vegetal',ref=-17,tr=dict(cnt=14,pitch=(1.0,1.3),hpf=1500,len=0.3,glen=(0.02,0.06),lpf=8000)),
'herbes_hautes':dict(c=[G(GRASS,6,1500,0.4,(1.0,1.2),(0.03,0.08),0.1)],casse='vegetal',ref=-18,tr=dict(src=GRASS,cnt=8,pitch=(1.0,1.25),hpf=1500,len=0.4,glen=(0.04,0.1))),
'fleurs':dict(c=[G(LEAF,5,2500,0.25,(1.1,1.3),(0.01,0.03),0.05)],casse='vegetal',ref=-22,tr=dict(cnt=6,pitch=(1.1,1.35),hpf=2500,len=0.2)),
'fougere':dict(c=[G(LEAF,10,1800,0.35,(0.75,0.95),(0.03,0.07),0.12)],casse='vegetal',ref=-19,tr=dict(cnt=12,pitch=(0.7,0.95),hpf=1800,len=0.35,glen=(0.03,0.08))),
'champignon':dict(c=[L(SOFT,(1.25,1.35),1500,None,0.6),SQ(0.35)],casse='mou',ref=-16),
'cactus':dict(c=[L(SOFT,(1.05,1.15),None,None,0.4),L(CHOP,(1.4,1.6),4000,None,0.35),G(SAND,4,3000,0.1)],casse='vegetal',ref=-14),
'lianes':dict(c=[CR(420,0.25),G(LEAF,5,1200,0.2,(0.5,0.7),(0.02,0.05))],casse='vegetal',ref=-16),
'algues':dict(c=[L(SPLASH,(1.1,1.3),2000,None,0.3),L(SOFT,(0.9,1.0),600,None,0.4),SQ(0.25)],casse='mou',ref=-18,tr=dict(src=SPLASH,cnt=3,pitch=(1.1,1.4),hpf=None,len=0.3,glen=(0.05,0.12),lpf=2500)),
'cultures':dict(c=[L(GRASS,(1.05,1.15),None,None,0.5),L(SOFT,(0.9,1.0),400,None,0.4)],casse='vegetal',ref=-17),
'feuilles_mortes':dict(c=[G(LEAF,25,2500,0.5,(1.0,1.4),(0.008,0.03),0.1),L(SOFT,(0.9,1.0),400,None,0.3)],casse='vegetal',ref=-15),
'nenuphar':dict(c=[L(SPLASH,(1.25,1.4),3000,None,0.3),L(SOFT,(0.9,1.0),500,None,0.4)],casse='mou',ref=-18),
'pousse':dict(c=[L(SOFT,(0.9,1.0),600,None,0.6),G(CRUMB,4,None,0.2,lpf=2500)],casse='vegetal',ref=-17),
'laine':dict(c=[L(SOFT,(0.75,0.85),800,None,0.8),G(LEAF,6,None,0.12,(0.45,0.55),lpf=2500)],casse='tissu',ref=-17),
'toile':dict(c=[G(LEAF,8,800,0.3,(0.5,0.7),(0.03,0.08)),TH(400,0.3)],casse='tissu',ref=-15),
'corde':dict(c=[CR(300,0.2),G(LEAF,5,None,0.15,(0.45,0.6),lpf=2500)],casse='tissu',ref=-16),
'verre':dict(c=[L(GLASS,(1.05,1.15),None,None,1.0)],pas=[L(STONE,(1.2,1.3),None,None,1.0)],pose=[L(GLASS,(1.25,1.35),None,None,1.0)],casse='verre_orig',ref=-12),   # au plus près des prises d'origine
'ceramique':dict(c=[L(KNOCK,(1.05,1.15),None,None,0.5),B((500,650),[1,1.6,2.2,3.1],0.12,0.3)],casse='ceramique',ref=-13),
'torche':dict(c=[L(PUFF,(0.9,1.1),2000,None,0.5),L(WOOD,(1.2,1.3),None,None,0.3)],casse='bois',ref=-17),
'lanterne':dict(c=[L(METAL,(1.25,1.35),6000,None,0.3),L(GLASS,(1.4,1.6),None,None,0.2),TH(400,0.2)],casse='verre',ref=-14),
'bougie':dict(c=[L(SOFT,(1.5,1.7),None,None,0.4)],casse='mou',ref=-22),
'levier':dict(c=[L(WOOD,(1.0,1.1),None,None,0.5),L(METAL,(1.1,1.2),4000,None,0.2)],casse='bois',ref=-14),
'plaque':dict(c=[L(STONE,(0.95,1.05),None,None,0.7),B((250,300),[1,2.0],0.06,0.2)],casse='pierre',ref=-12),
'bloc_pousse':dict(c=[L(STONE,(0.68,0.75),None,None,0.85),TH(180,0.6),B((110,140),[1,2.2],0.08,0.3)],casse='pierre',ref=-10),
'rail':dict(c=[L(METAL,(0.75,0.85),4000,None,0.5),L(WOOD,(0.9,1.0),None,None,0.3)],casse='metal',ref=-12),
'miroir':dict(c=[L(METAL,(0.85,0.95),5000,None,0.35),L(GLASS,(1.0,1.1),None,None,0.3),RG([1400,1600],0.4,0.1)],casse='verre',ref=-12),
'horloge':dict(c=[L(WOOD,(1.05,1.15),None,None,0.5),L(METAL,(1.8,2.2),8000,None,0.1)],casse='bois',ref=-14),
'atelier':dict(c=[L(WOOD,(0.75,0.85),None,None,0.6),L(METAL,(0.7,0.8),3500,None,0.25),TH(200,0.5)],casse='bois',ref=-11),
'toile_araignee':dict(c=[G(LEAF,6,None,0.2,(0.4,0.5),(0.03,0.08),lpf=1500),SQ(0.15)],casse='tissu',ref=-20,tr=dict(cnt=6,pitch=(0.4,0.5),hpf=None,len=0.3,glen=(0.03,0.08),lpf=1500)),
'coquillage':dict(c=[L(KNOCK,(1.9,2.1),None,1500,0.5)],casse='ceramique',ref=-16),
'nourriture':dict(c=[L(SOFT,(1.15,1.25),1500,None,0.5),SQ(0.15)],casse='mou',ref=-18),
'statue':dict(c=[L(STONE,(0.72,0.78),None,None,0.85),TH(170,0.7),B((130,160),[1,2.3,3.6],0.1,0.3)],casse='pierre',ref=-10),
'autel':dict(c=[L(STONE,(0.72,0.78),None,None,0.8),TH(170,0.6),RG([220,246.9,293.7],1.0,0.08)],casse='pierre',ref=-10),
'meca_bois':dict(c=[L(WOOD,(0.68,0.75),None,None,0.8),B((90,120),[1,1.8,2.7],0.2,0.35),TH(180,0.5)],casse='bois',ref=-11),
}
def bell(k):
    f=rng.uniform(220,330); parts=[0.5,1,1.19,1.5,2,2.5,3,4.2]; return modal([f*p for p in parts],[4,3.5,3,2.5,2,1.5,1.2,0.8],[0.6,1,0.7,0.5,0.45,0.3,0.25,0.15],5.0)*0.5*k
_contact=contact
def contact(rec,k,n,lpf=None):
    if any(c[0]=='bell' for c in rec['c']): return mix(n,(bell(k),0,1),(lp(burst(0.03,600),300)*0.3*k,0,1))
    return _contact(rec,k,n,lpf)
def casse(code,rec):
    n=int(2.0*SR); imp=contact(rec,1.5,n); st=rec['casse']
    if st=='pierre':
        rup=mix(n,(resample(pick(STONE),rng.uniform(0.7,0.85)),0.012,1.0),(lp(burst(0.06,900),250),0.01,0.8),(resample(pick(CRACK),rng.uniform(0.6,0.8)),0.03,0.6))
        frag=sum(grains(hp(x,500),n,10,(0.02,0.07),0.3,t0=0.1,spread=0.5,pitch=(1.0,1.6)) for x in (pick(CRUMB),pick(GRAV)))
    elif st=='terre':
        rup=lp(pick(SOFT),600)*0.8; frag=lp(grains(pick(CRUMB),n,22,(0.02,0.07),0.3,t0=0.03,spread=0.45,pitch=(0.7,1.0)),3000)
    elif st=='bois':
        rup=mix(n,(resample(pick(CHOP),rng.uniform(0.85,1.0)),0.02,0.9),(resample(pick(CRACK),0.8),0.05,0.5)); frag=grains(pick(WOODL),n,6,(0.03,0.08),0.25,t0=0.18,spread=0.4,pitch=(1.1,1.5))
    elif st=='verre':
        m=int(0.25*SR); eclat=hp(rng.standard_normal(m),2200)*np.exp(-np.linspace(0,7,m))*0.5   # l'éclatement : un bruit clair et bref
        rup=mix(n,(resample(pick(GLASS),rng.uniform(0.95,1.1)),0,1.0),(eclat,0.003,1)); frag=grains(pick(GLASS),n,14,(0.01,0.05),0.35,t0=0.05,spread=0.6,pitch=(1.0,1.7))
        frag=frag+sum(mix(n,(modal([f,f*2.3],[0.3,0.2],[1,0.4],0.5),rng.uniform(0.05,0.5),0.05)) for f in rng.uniform(2000,4500,6))
    elif st=='verre_orig':   # comme le son d'origine : la prise de verre, une seconde plus aiguë juste après, un peu de miettes
        imp=np.zeros(n); rup=mix(n,(resample(pick(GLASS),rng.uniform(0.92,0.98)),0,0.72),(resample(pick(GLASS),rng.uniform(1.24,1.32)),rng.uniform(0.04,0.06),0.4),(resample(pick(CRUMB),rng.uniform(1.5,1.7)),0.03,0.16)); frag=np.zeros(n)
    elif st=='ceramique':
        rup=mix(n,(resample(pick(KNOCK),rng.uniform(1.0,1.2)),0,0.8),(resample(pick(CRACK),1.1),0.01,0.4)); frag=grains(hp(pick(KNOCK),500),n,14,(0.015,0.05),1.0,t0=0.05,spread=0.5,pitch=(1.3,2.0))+lp(grains(pick(GRAV),n,8,(0.02,0.05),0.3,t0=0.08,spread=0.4,pitch=(1.2,1.6)),6000)   # les tessons qui retombent
    elif st=='metal':
        rup=contact(rec,1.0,n); frag=lp(grains(pick(METAL),n,4,(0.04,0.1),0.2,t0=0.25,spread=0.5,pitch=(0.6,0.85)),3500)
    elif st=='cristal':
        rup=resample(pick(CRACK),0.7); frag=sum(mix(n,(couche(RG([1046.5,1174.7,1318.5,1568.0,2093.0],1.0,0.2),1,n),rng.uniform(0.03,0.6),1)) for _ in range(8))
    elif st=='os':
        rup=resample(pick(CRACK),1.2)*0.7; frag=grains(pick(KNOCK),n,10,(0.01,0.03),0.3,t0=0.05,spread=0.5,pitch=(1.5,2.2))
    elif st=='vegetal':
        rup=mix(n,(hp(grains(LEAF,n,24,(0.01,0.05),0.4,spread=0.2,pitch=(0.7,1.2)),800),0,1),(resample(pick(CHOP),1.5)*0.3,0.02,1)); frag=lp(grains(pick(CRUMB),n,6,(0.02,0.05),0.15,t0=0.1,spread=0.3),2500)
    elif st=='tissu':
        m=int(0.35*SR); x=bp(rng.standard_normal(m),900,5000)*(0.5+0.5*np.sign(np.sin(2*np.pi*np.cumsum(rng.uniform(60,160,m))/SR)))*np.sin(np.pi*np.linspace(0,1,m))**0.5
        rup=x*0.4; frag=np.zeros(n)
    elif st=='papier':
        rup=lp(hp(grains(LEAF,n,12,(0.02,0.06),0.35,spread=0.3,pitch=(0.7,1.0)),900),6000); frag=lp(pick(SOFT),800)*0.6   # pages qui se froissent, le livre qui tombe
    else:   # mou : ça s'écrase
        rup=mix(n,(couche(SQ(0.6),1.2,n),0,1),(lp(pick(SOFT),500),0,0.6)); frag=np.zeros(n)
    frag=pad(frag,n)*np.exp(-np.arange(n)/SR/0.6)
    return mix(n,(imp,0,0.8),(pad(rup,n),0,1),(frag,0,1))
def traverse(rec):
    t=rec.get('tr',{}); n=int(0.7*SR); src=t.get('src',LEAF)
    x=grains(hp(src if not isinstance(src,list) else pick(src),t['hpf']) if t.get('hpf') else (src if not isinstance(src,list) else pick(src)),n,t.get('cnt',12),t.get('glen',(0.02,0.06)),0.4,spread=t.get('len',0.3),pitch=t.get('pitch',(0.9,1.1)))
    if t.get('lpf'): x=lp(x,t['lpf'])
    return x
def gestes(code):
    sons=M[code][3]; toks=[x.strip() for x in sons.split('·')]; g=set()
    for x in toks:
        x=x.split(' (')[0]
        if x=='pas': g|={'pas'}
        if x in ('coup',"coup d'outil"): g.add('hit')
        if x=='casse': g.add('break')
        if x=='pose': g.add('place')
        if x=='traverser': g.add('through')
    g|={'hit','break','place'}   # tout bloc se frappe, se casse et se pose
    if code in ('bloc_pousse','plaque'): g.add('pas')
    return g
M=json.load(open(sys.argv[1] if len(sys.argv)>1 else '/tmp/sons/blocs.json'))['M']
NB={'walk':8,'run':5,'crouch':4,'land':3,'hit':6,'break':4,'place':4,'through':6}
def main(seulement=None):
    files=[]
    for i,(code,rec) in enumerate(sorted(R.items())):
        if seulement and code not in seulement: continue
        rng.bit_generator.state=np.random.default_rng(7000+sum(map(ord,code))).bit_generator.state
        g=gestes(code); ref=rec['ref']
        P.F[code]=(lambda k,n,rec=rec: contact(dict(c=rec['pas']),k,n)) if 'pas' in rec else (lambda k,n,rec=rec: contact(rec,k,n))
        if 'pas' in g:
            for mode in ['walk','run','crouch','land']:
                for j in range(NB[mode]): files.append(save(f'mat_{code}_step_{mode}_{j+1:02d}' if mode!='land' else f'mat_{code}_land_{j+1:02d}',P.pas(code,mode,j),ref-(8 if mode=='crouch' else 0)+(2 if mode in('run','land') else 0)))
        n=int(1.6*SR)
        if 'hit' in g:
            for j in range(NB['hit']): files.append(save(f'mat_{code}_hit_{j+1:02d}',contact(rec,1.3,n),ref+2))
        if 'break' in g:
            for j in range(NB['break']): files.append(save(f'mat_{code}_break_{j+1:02d}',casse(code,rec),ref+4))
        if 'place' in g:
            for j in range(NB['place']): files.append(save(f'mat_{code}_place_{j+1:02d}',contact(dict(c=rec['pose']),0.8,n) if 'pose' in rec else mix(n,(contact(rec,0.8,n),0,1),(grains(bp(pick(SAND),600,4000),n,4,(0.01,0.03),0.08,spread=0.03),0,1)),ref))
        if 'through' in g:
            for j in range(NB['through']): files.append(save(f'mat_{code}_through_{j+1:02d}',traverse(rec),ref-2))
    print(len(files))
if __name__=='__main__': main()
