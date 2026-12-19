import sys; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from synth import *
GRASS=recs('stepgrass'); LEAF=rec('leaf_0'); SOFT=recs('soft'); STONE=recs('stepstone'); ROCK=recs('rockhi'); CRUMB=recs('crumble'); GRAV=recs('gravel'); SAND=recs('sand')
PLANK=recs('plank'); WOOD=recs('wood'); WOODL=recs('woodl'); KNOCK=recs('knock'); METAL=recs('metal'); CRACK=recs('crack'); CHOP=recs('chopdry'); GLASS=recs('glass')
pick=lambda L: L[rng.integers(len(L))]
def seg(src,start_frac,dur):
    s=int(start_frac*max(0,len(src)-int(dur*SR))); return src[s:s+int(dur*SR)]
# ——— couches par matière (k = force du contact 0..1.5)
def herbe(k,n):
    body=lp(pick(SOFT),220+120*k)*0.9*k                           # la terre dessous, sourde
    rust=bp(resample(pick(GRASS),rng.uniform(0.88,1.12)),900,9000)*(0.55+0.3*k)   # prise réelle de pas dans l'herbe
    blades=grains(hp(LEAF,2500),n,int(6+10*k),(0.008,0.03),0.25*k,spread=0.06+0.05*k,pitch=(0.9,1.3))  # brins qui se froissent
    return mix(n,(body,0.0,1),(rust,0.003,1),(blades,0.005,1))
def pierre(k,n):
    st=resample(pick(STONE),rng.uniform(0.9,1.08))*(0.7+0.4*k)
    body=modal([rng.uniform(190,240),rng.uniform(410,520),rng.uniform(780,950),rng.uniform(1500,1900)],[0.05,0.04,0.03,0.02],[1,0.6,0.35,0.2],0.12)*burst(0.12,3000).std()*0+modal([rng.uniform(190,240),rng.uniform(410,520),rng.uniform(780,950)],[0.05,0.035,0.025],[1,0.5,0.3],0.12)*0.25*k
    grit=grains(hp(pick(GRAV),1800),n,int(4+8*k),(0.004,0.015),0.18*k,t0=0.004,spread=0.05,pitch=(1.0,1.5))  # grains de sable sous la semelle
    return mix(n,(st,0,1),(body,0,1),(grit,0.002,1))
def creak(dur,pitch):
    """grincement physique : glissement-adhérence (une suite d'à-coups) filtrée par les modes d'une planche"""
    n=int(dur*SR); rate=interp_curve([(0,pitch*0.7),(dur*0.35,pitch*1.25),(dur*0.7,pitch*0.95),(dur,pitch*1.1)],n)*(1+0.08*rng.standard_normal(n).cumsum()/np.sqrt(np.arange(1,n+1)))
    ph=np.cumsum(rate/SR); imp=np.diff(np.floor(ph),prepend=0)*(0.6+0.4*rng.random(n))
    body=modal([210,330,560,890,1340],[0.08,0.06,0.05,0.04,0.03],[1,0.8,0.6,0.4,0.25],0.2)
    y=np.convolve(imp,body)[:n]*np.sin(np.pi*np.linspace(0,1,n))**0.6
    return bp(y,150,3500)
def plancher(k,n,grince=False):
    p=resample(pick(PLANK+WOOD),rng.uniform(0.85,1.05))*(0.6+0.3*k)
    hollow=modal([rng.uniform(95,120),rng.uniform(175,210),rng.uniform(255,300),rng.uniform(380,450)],[0.18,0.14,0.1,0.08],[1,0.7,0.45,0.3],0.3)*0.35*k   # la planche creuse au-dessus des solives
    out=mix(n,(p,0,1),(hollow,0.001,1))
    if grince: out=mix(n,(out,0,1),(creak(rng.uniform(0.18,0.35),rng.uniform(180,420)),rng.uniform(0.03,0.08),0.35))
    return out
def fer(k,n,damp=1.0,ringk=0.12):
    # fer massif, très grave et proche de la roche : un corps sourd et dense, un grain de pierre, à peine un reflet métallique
    f0=rng.uniform(70,85); ratios=[1,1.58,2.33,2.92,3.67]
    ring=modal([f0*r for r in ratios],[d*damp for d in [0.45,0.33,0.25,0.2,0.15]],[1,0.5,0.3,0.15,0.08],1.0,spread=0.01)*ringk*k
    roche=lp(resample(pick(STONE),rng.uniform(0.6,0.7)),2500)*(0.45+0.3*k)
    hit=lp(resample(pick(METAL),rng.uniform(0.38,0.46)),1800)*(0.2+0.12*k)
    thud=lp(burst(0.06,350),150)*1.1*k
    return lp(mix(n,(roche,0,1),(hit,0,1),(ring,0,1),(thud,0,1)),3500)
def aether(k,n,chante=True):
    st=hp(resample(pick(STONE),rng.uniform(1.02,1.15)),160)*(0.7+0.4*k)   # marbre : plus net et plus serré que la pierre brute
    body=modal([rng.uniform(260,300),rng.uniform(600,680),rng.uniform(1150,1300)],[0.06,0.045,0.03],[1,0.5,0.3],0.12)*0.22*k
    base=rng.choice([392.0,440.0,523.25]); sing=modal([base,base*1.5,base*2,base*3.01],[1.4,1.1,0.9,0.6],[0.5,0.35,0.3,0.12],1.6)  # le marbre qui chante doucement
    sing*=np.minimum(1,T(1.6)/0.04)*(0.05 if chante else 0.0)*k
    return mix(n,(st,0,1),(body,0,1),(sing,0.004,1))
def fer_pas(k,n): return fer(k,n,damp=0.3,ringk=0.07)
def aether_pas(k,n): return aether(k,n,chante=rng.random()<0.4)
F={'herbe':herbe,'pierre':pierre,'plancher':plancher,'fer':fer,'aether':aether}
REF={'herbe':-14,'pierre':-10,'plancher':-11,'fer':-12,'aether':-10}  # niveaux de référence (crête), relatifs
def pas(mat,mode,i):
    # talon puis pointe ; l'écart et la force selon l'allure
    g={'walk':(rng.uniform(0.055,0.085),1.0,0.45),'run':(rng.uniform(0.03,0.045),1.35,0.6),'crouch':(rng.uniform(0.09,0.13),0.45,0.35),'land':(rng.uniform(0.012,0.025),1.6,1.2)}[mode]
    n=int(1.6*SR) if mat in ('fer','aether') else int(0.6*SR)
    kw={'grince':True} if mat=='plancher' and rng.random()<0.25 and mode!='run' else {}
    FP={'fer':fer_pas,'aether':aether_pas}.get(mat,F[mat]); heel=FP(g[1],n,**kw) if kw else FP(g[1],n); toe=FP(g[1]*g[2],n)
    gear=grains(hp(LEAF,3000),n,4 if mode!='crouch' else 2,(0.01,0.03),0.04*g[1],spread=0.08,pitch=(0.6,0.8))   # tissu et cuir de l'équipement
    o=mix(n,(heel,0,1),(toe,g[0],0.8 if mode!='land' else 1.0),(gear,0,1))
    if mode=='land': o=mix(n,(o,0,1),(lp(burst(0.05,400),180),0,0.5))
    return o
def coup(mat,i):
    n=int(1.6*SR) if mat in('fer','aether') else int(0.6*SR)
    o=F[mat](1.3,n); return o
def casse(mat,i):
    n=int(2.0*SR)
    imp=F[mat](1.5,n)
    if mat=='herbe':   # la motte s'arrache : déchirure de racines, terre qui retombe
        rup=grains(hp(LEAF,1500),n,30,(0.01,0.04),0.35,t0=0.03,spread=0.18,pitch=(0.7,1.1)); frag=grains(lp(pick(CRUMB),3500),n,18,(0.02,0.06),0.3,t0=0.12,spread=0.35)
    elif mat=='plancher':   # le bois se fend
        rup=mix(n,(resample(pick(CHOP),rng.uniform(0.85,1.0)),0.02,0.9),(resample(pick(CRACK),0.8),0.05,0.5)); frag=grains(pick(WOODL),n,6,(0.03,0.08),0.25,t0=0.18,spread=0.4,pitch=(1.1,1.5))
    elif mat=='fer':   # le métal se décroche, sonne et retombe
        rup=fer(1.0,n,damp=1.3); frag=lp(grains(pick(METAL),n,5,(0.04,0.1),0.25,t0=0.25,spread=0.5,pitch=(0.55,0.8)),3000)
    else:   # la pierre se fragmente
        rup=mix(n,(resample(pick(STONE),rng.uniform(0.7,0.85)),0.012,1.0),(lp(burst(0.06,900),250),0.01,0.8),(resample(pick(CRACK),rng.uniform(0.6,0.8)),0.03,0.6))
        frag=sum(grains(hp(x,500),n,10,(0.02,0.07),0.3,t0=0.1,spread=0.5,pitch=(1.0,1.6)) for x in (pick(CRUMB),pick(GRAV)))
        if mat=='aether': frag=frag+modal([1046.5,1568,2093],[1.2,0.9,0.7],[0.4,0.3,0.2],2.0)*0.08
    # chute des fragments : de plus en plus rares
    frag*=np.exp(-np.arange(n)/SR/0.6)
    return mix(n,(imp,0,1),(rup,0,1),(frag,0,1))
def pose(mat,i):
    n=int(1.2*SR) if mat in ('fer','aether') else int(0.5*SR)
    o=F[mat](0.8,n); scrape=grains(bp(pick(SAND),600,4000),n,5,(0.01,0.03),0.1,spread=0.03)
    return mix(n,(o,0,1),(scrape,0.0,1))
def main():
  files=[]
  for mat in F:
      rng.bit_generator.state=np.random.default_rng(5000+list(F).index(mat)).bit_generator.state  # chaque matière son tirage
      for mode,cnt in [('walk',12),('run',8),('crouch',6),('land',4)]:
          for i in range(cnt): files.append(save(f'mat_{mat}_step_{mode}_{i+1:02d}' if mode!='land' else f'mat_{mat}_land_{i+1:02d}',pas(mat,mode,i),REF[mat]-(8 if mode=='crouch' else 0)+(2 if mode in('run','land') else 0)))
      for i in range(8): files.append(save(f'mat_{mat}_hit_{i+1:02d}',coup(mat,i),REF[mat]+2))
      for i in range(5): files.append(save(f'mat_{mat}_break_{i+1:02d}',casse(mat,i),REF[mat]+4))
      for i in range(5): files.append(save(f'mat_{mat}_place_{i+1:02d}',pose(mat,i),REF[mat]))
      if mat=='plancher':
          for i in range(4): files.append(save(f'mat_plancher_grincement_{i+1:02d}',creak(rng.uniform(0.3,0.6),rng.uniform(160,480)),REF[mat]-6))
  print(len(files))

if __name__=='__main__': main()
