"""Phase 3, le combat : souffle des armes selon leur classe, impacts selon la cible et le tranchant, parades et boucliers,
parade parfaite reconnaissable, garde brisée, arc et flèches, arme qui casse. Un tirage par jeu de sons."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from synth import *
import proto_materiaux as P
from proto_materiaux import SOFT, STONE, ROCK, CRUMB, GRAV, WOOD, WOODL, KNOCK, METAL, CRACK, CHOP, LEAF
BLADE=recs('blade'); WHOOSH=recs('whoosh'); PUFF=recs('puff')
def add(*xs):
    n=max(len(x) for x in xs); return sum(pad(x,n) for x in xs)
def pick(L): return L if isinstance(L,np.ndarray) else L[rng.integers(len(L))]
def air(d,f0,f1,q=1.6,amp=1.0,shape=1.5):
    """le souffle d'un objet qui fend l'air : un bruit dont la bande glisse (plus aigu quand ça va vite), enveloppe en cloche"""
    n=int(d*SR); x=rng.standard_normal(n); fc=interp_curve([(0,f0),(d*0.45,(f0+f1)/2*1.1),(d,f1)],n)
    y=lp(formant(x,[fc],[fc.mean()/q],[1]),max(f0,f1)*2.2,4); e=np.sin(np.pi*np.linspace(0,1,n)**0.8)**shape   # pas de sifflement au-dessus de la bande
    return y*e*amp
def slap(d=0.03,f=(600,2500)): n=int(d*SR); return bp(rng.standard_normal(n),*f)*np.exp(-np.linspace(0,6,n))
def thud(f=160,d=0.06): return lp(burst(d,f*2),f)
def plate(f0,t60=0.35,amp=1.0): r=[1,1.52,2.31,3.08,4.17]; return modal([f0*x*rng.uniform(0.99,1.01) for x in r],[t60*(0.8**i) for i in range(5)],[1,0.6,0.4,0.25,0.12],t60*1.6)*amp
def cristal(base,t60=0.8,amp=1.0): return modal([base,base*2.0,base*2.76,base*4.07],[t60,t60*0.7,t60*0.5,t60*0.3],[1,0.45,0.3,0.12],t60*1.5)*amp
# ——— souffles
def swing(classe,fort=False,ether=False):
    k=1.35 if fort else 1.0
    if classe=='leger': d=rng.uniform(0.16,0.2); x=add(air(d*k,rng.uniform(3200,3800),rng.uniform(1600,2000),2.0),resample(pick(BLADE),rng.uniform(1.2,1.35))*0.35)
    elif classe=='moyen': d=rng.uniform(0.25,0.3); x=add(air(d*k,rng.uniform(2200,2600),rng.uniform(800,1000),1.8),resample(pick(BLADE),rng.uniform(0.95,1.05))*0.4)
    elif classe=='lourd': d=rng.uniform(0.38,0.45); x=add(air(d*k,rng.uniform(1000,1200),rng.uniform(350,450),1.4,1.2),resample(pick(WHOOSH),rng.uniform(0.7,0.8))*0.5)
    elif classe=='lance': d=rng.uniform(0.22,0.27); x=air(d*k,rng.uniform(900,1100),rng.uniform(1700,2000),2.2,1.0,2.2)
    else: d=0.2; x=lp(resample(pick(PUFF),rng.uniform(0.9,1.1)),3000)*0.8
    if fort: x=mix(len(x)+int(0.1*SR),(x,0,1.25),(lp(air(d*k,600,250,1.2),900),0.02,0.6))   # le coup appuyé : plus long, plus d'air déplacé
    if ether: x=add(x,cristal(rng.choice([1318.5,1568.0]),0.45)*0.12)   # la lame d'éther chante en passant
    return x
# ——— impacts (la cible ; le souffle de l'arme est un son à part)
def impact(cible,arete):
    n=int(1.2*SR); tr=arete=='tranchant'
    if cible=='chair':
        parts=[(lp(pick(SOFT),380),0,1.0 if not tr else 0.7),(slap(0.035,(500,2200) if tr else (300,1400)),0.002,0.8),(thud(150 if not tr else 200),0,0.8 if not tr else 0.5)]
        if tr: parts.append((hp(slap(0.045,(2500,7000)),2000),0.0,0.5))   # le fil qui entame
    elif cible=='os':
        parts=[(hp(resample(pick(KNOCK),rng.uniform(1.25,1.4)),400),0,0.8),(resample(pick(CRACK),rng.uniform(1.3,1.5)),0.004,0.45 if not tr else 0.25),(lp(pick(SOFT),400),0,0.4),(grains(pick(KNOCK),n,4,(0.01,0.03),0.2,t0=0.03,spread=0.12,pitch=(1.6,2.2)),0,1)]
    elif cible=='armure':
        f0=rng.uniform(380,480) if tr else rng.uniform(260,330)
        parts=[(lp(resample(pick(METAL),rng.uniform(0.95,1.05) if tr else rng.uniform(0.7,0.8)),6000 if tr else 3500),0,0.8),(plate(f0,0.35 if tr else 0.25),0,0.35),(thud(180),0,0.6 if not tr else 0.3),
               (grains(hp(pick(METAL),3000),n,8,(0.005,0.02),0.12,t0=0.01,spread=0.15,pitch=(1.6,2.0)),0,1)]   # les mailles qui tintent dessous
    elif cible=='bois':
        parts=[(resample(pick(CHOP),rng.uniform(0.95,1.05)),0,0.9)] if tr else [(resample(pick(WOOD),rng.uniform(0.75,0.85)),0,0.9),(thud(170),0,0.6)]
        parts.append((modal([rng.uniform(140,170),rng.uniform(260,300)],[0.12,0.08],[1,0.5],0.3),0,0.25))
    elif cible=='pierre':
        parts=[(resample(pick(STONE),rng.uniform(0.85,0.95)),0,0.8),(resample(pick(ROCK),rng.uniform(0.9,1.0)),0,0.4 if tr else 0.25),(thud(160),0,0.5),(grains(hp(pick(GRAV),1500),n,8,(0.01,0.04),0.25,t0=0.01,spread=0.2,pitch=(1.0,1.4)),0,1)]
    elif cible=='metal':
        parts=[(lp(resample(pick(METAL),rng.uniform(0.58,0.68)),4000),0,0.8),(plate(rng.uniform(150,200),0.6),0,0.35),(thud(170),0,0.6),(lp(grains(pick(METAL),n,6,(0.01,0.03),0.12,t0=0.04,spread=0.2,pitch=(1.2,1.5)),5000),0,1)]   # engrenages qui cliquettent
    else:   # éther : la lame traverse en partie, un choc étouffé et un chant de cristal qui retombe
        b=rng.choice([659.3,739.99,830.6]); m=int(0.9*SR); gl=np.sin(2*np.pi*np.cumsum(interp_curve([(0,b*2),(0.9,b)],m))/SR)*np.exp(-np.linspace(0,4,m))
        parts=[(lp(pick(SOFT),300),0,0.6),(gl,0.0,0.18),(cristal(b,0.6),0,0.2),(air(0.25,2500,900,2.0),0,0.4)]
    return mix(n,*parts)
# ——— parades et boucliers
def parade_parfaite(ether=False):
    # le signal à reconnaître : un « ting » clair et net, toujours de la même famille de hauteur, bref, au-dessus d'un choc sourd
    n=int(1.2*SR); f=880.0*rng.uniform(0.985,1.015)
    parts=[(cristal(f,0.7),0,0.55),(hp(resample(pick(METAL),rng.uniform(1.25,1.35)),1500),0,0.35),(thud(200),0,0.5)]
    if ether: parts+=[(cristal(1318.5*rng.uniform(0.99,1.01),0.9),0.015,0.35),(air(0.35,1500,4000,2.5,0.5),0.02,0.5)]   # l'éther qui renvoie le coup : un chant qui monte
    return mix(n,*parts)
def bloc(bouclier):
    n=int(1.0*SR)
    if bouclier=='bois': return mix(n,(resample(pick(WOOD),rng.uniform(0.7,0.8)),0,0.9),(thud(160),0,0.8),(modal([rng.uniform(110,140),rng.uniform(220,260)],[0.15,0.1],[1,0.5],0.3),0,0.3))
    if bouclier=='fer': return mix(n,(lp(resample(pick(METAL),rng.uniform(0.7,0.8)),3500),0,0.7),(plate(rng.uniform(280,340),0.3),0,0.3),(resample(pick(WOOD),0.75),0,0.5),(thud(170),0,0.6))
    if bouclier=='acier': return mix(n,(lp(resample(pick(METAL),rng.uniform(0.85,0.95)),5500),0,0.75),(plate(rng.uniform(420,500),0.4),0,0.32),(thud(190),0,0.5))
    if bouclier=='ether':   # le halo encaisse : un bourdon de cristal bref, un souffle absorbé
        b=rng.choice([523.25,587.3]); return mix(n,(cristal(b,0.45),0,0.3),(lp(pick(SOFT),300),0,0.6),(air(0.25,900,2400,2.0,0.6),0,0.6))
    return np.zeros(n)
def surcharge():
    n=int(1.6*SR); m=int(1.2*SR); f=interp_curve([(0,1400),(1.2,300)],m); gl=np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-np.linspace(0,3,m))*(rng.random(m)>0.25)
    return mix(n,(resample(pick(CRACK),0.9),0,0.8),(lp(gl,3000),0.02,0.35),(lp(hp(burst(0.3,6000),1500),7000),0.02,0.1))
def garde_brisee():
    # la garde vole en éclats : deux plaques désaccordées, un choc lourd, des pièces qui tremblent
    n=int(1.4*SR); f=rng.uniform(240,280)
    return mix(n,(plate(f,0.45),0,0.4),(plate(f*1.06,0.45),0.004,0.35),(lp(resample(pick(METAL),0.6),3500),0,0.8),(thud(140,0.08),0,0.9),(grains(pick(METAL),n,6,(0.02,0.05),0.15,t0=0.08,spread=0.4,pitch=(0.9,1.3)),0,1))
def bloque():
    n=int(0.9*SR); return mix(n,(lp(resample(pick(METAL),rng.uniform(0.75,0.85)),3500),0,0.7),(resample(pick(WOOD),0.8),0,0.5),(thud(170),0,0.5))
def riposte():
    n=int(0.5*SR); return mix(n,(air(0.2,1500,3500,2.5,0.7),0,1),(hp(resample(pick(BLADE),1.4),2500),0.05,0.4))
# ——— arc
def arc_tendre():
    n=int(0.7*SR); return mix(n,(P.creak(rng.uniform(0.35,0.5),rng.uniform(70,110)),0,0.5),(lp(P.creak(0.4,rng.uniform(380,520)),5000),0.05,0.12))   # le bois qui ploie, la corde qui se tend
def arc_decoche():
    n=int(0.8*SR); f=rng.uniform(105,135)
    corde=modal([f*k for k in range(1,8)],[0.18*(0.8**k) for k in range(7)],[1/(k) for k in range(1,8)],0.4)
    return mix(n,(corde,0,0.5),(thud(220,0.03),0,0.6),(hp(resample(pick(BLADE),rng.uniform(1.5,1.7)),1500),0.01,0.35))
def fleche(cible):
    n=int(0.8*SR)
    if cible=='chair': return mix(n,(thud(220,0.03),0,0.8),(slap(0.025,(700,2500)),0,0.6),(lp(pick(SOFT),400),0,0.5))
    vib=lambda f: np.sin(2*np.pi*f*T(0.35))*np.exp(-T(0.35)/0.08)*(1+0.5*np.sin(2*np.pi*27*T(0.35)))   # la hampe qui vibre
    if cible=='bois': return mix(n,(resample(pick(WOOD),rng.uniform(1.25,1.4)),0,0.8),(vib(rng.uniform(170,210)),0.005,0.12))
    if cible=='pierre': return mix(n,(hp(resample(pick(STONE),rng.uniform(1.35,1.5)),500),0,0.7),(hp(burst(0.004,8000),2500),0,0.3),(grains(pick(GRAV),n,3,(0.01,0.03),0.15,t0=0.02,spread=0.1,pitch=(1.4,1.8)),0,1))
    return mix(n,(lp(pick(SOFT),500),0,0.8),(vib(rng.uniform(150,180)),0.005,0.06))   # terre
def arme_casse():
    n=int(1.0*SR); return mix(n,(resample(pick(CRACK),rng.uniform(1.0,1.2)),0,0.8),(hp(modal([2400,3500,5100],[0.15,0.1,0.06],[1,0.6,0.3],0.3),1500),0.005,0.25),(resample(pick(METAL),1.3),0.005,0.4),(grains(pick(METAL),n,4,(0.02,0.05),0.2,t0=0.15,spread=0.4,pitch=(1.0,1.4)),0,1))
JEUX={}
for c in ['leger','moyen','lourd','lance','main']:
    JEUX[f'cbt_swing_{c}']=(6,lambda c=c: swing(c),-12)
    if c!='main': JEUX[f'cbt_swing_{c}_fort']=(5,lambda c=c: swing(c,True),-10)
JEUX['cbt_swing_ether']=(5,lambda: swing('moyen',False,True),-12)
for cible in ['chair','os','armure','bois','pierre','metal','ether']:
    for a in ['tranchant','contondant']: JEUX[f'cbt_hit_{cible}_{a}']=(5,lambda c=cible,a=a: impact(c,a),-9)
JEUX.update({'cbt_parade_parfaite':(4,lambda: parade_parfaite(),-8),'cbt_parade_ether':(4,lambda: parade_parfaite(True),-8),
    'cbt_bloc_bois':(5,lambda: bloc('bois'),-9),'cbt_bloc_fer':(5,lambda: bloc('fer'),-9),'cbt_bloc_acier':(5,lambda: bloc('acier'),-9),'cbt_bloc_ether':(5,lambda: bloc('ether'),-10),
    'cbt_surcharge_ether':(3,surcharge,-8),'cbt_garde_brisee':(4,garde_brisee,-8),'cbt_bloque':(5,bloque,-10),'cbt_riposte':(3,riposte,-12),
    'cbt_arc_tendre':(4,arc_tendre,-14),'cbt_arc_decoche':(5,arc_decoche,-11),'cbt_fleche_chair':(4,lambda: fleche('chair'),-11),'cbt_fleche_bois':(4,lambda: fleche('bois'),-11),
    'cbt_fleche_pierre':(4,lambda: fleche('pierre'),-11),'cbt_fleche_terre':(4,lambda: fleche('terre'),-13),'cbt_arme_casse':(3,arme_casse,-9)})
def main(seulement=None):
    files=[]
    for name,(cnt,f,lvl) in JEUX.items():
        if seulement and name not in seulement: continue
        rng.bit_generator.state=np.random.default_rng(9000+sum(map(ord,name))).bit_generator.state
        for i in range(cnt): files.append(save(f'{name}_{i+1:02d}',f(),lvl))
    print(len(files),'fichiers,',len(JEUX),'jeux')
if __name__=='__main__': main()
