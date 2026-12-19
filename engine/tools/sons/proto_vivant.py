import sys; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from synth import *
from proto_materiaux import pick, SOFT, CRUMB, GRAV, STONE, ROCK, CRACK, LEAF, recs as _r
WHOOSH=recs('whoosh'); PUFF=recs('puff'); SNORT=recs('snort')
def breath(dur,f1=700,f2=1300,amp=1.0,inhale=False):
    n=int(dur*SR); x=rng.standard_normal(n); e=np.sin(np.pi*np.linspace(0,1,n))**(1.5 if inhale else 0.8)
    return formant(x,[f1,f2,2600],[300,400,600],[1,0.6,0.3])*e*amp
# ——— LOUP : voix à source glottique + formants de canidé (gueule longue : formants bas et rapprochés)
def loup_voix(f0c,dur,fs,amp_c,breathy=0.25,rough=0.0,sub=0.0):
    n=int(dur*SR); f0=interp_curve(f0c,n); vib=1+0.012*np.sin(2*np.pi*rng.uniform(4.5,6)*np.arange(n)/SR)
    g=glottal(f0*vib,shimmer=0.05+rough,jitter=0.004+rough*0.04)
    if sub: g+=sub*glottal(f0*vib/2,shimmer=0.2,jitter=0.02)
    if rough: g*=1+rough*3*np.sin(2*np.pi*rng.uniform(22,32)*np.arange(n)/SR)   # fry de grognement
    v=formant(g,[interp_curve(fs[0],n),interp_curve(fs[1],n),2800],[120,160,300],[1,0.7,0.25])
    v+=breathy*formant(rng.standard_normal(n),[interp_curve(fs[0],n),interp_curve(fs[1],n)],[300,400],[0.5,0.3])*np.abs(g).mean()*3
    return v*interp_curve(amp_c,n)
def hurlement(i):
    # « AAAOUUUUUUH » : la gueule s'ouvre sur un A, se referme en O puis en OU qu'il tient longtemps ; la voix monte, tient, retombe à la fin
    d=rng.uniform(3.4,4.4); top=rng.uniform(290,330); s=rng.uniform(200,225); a=rng.uniform(0.45,0.6)
    f1=[(0,720),(a,760),(a+0.35,520),(a+0.8,330),(d*0.85,310),(d,280)]
    f2=[(0,1200),(a,1250),(a+0.35,900),(a+0.8,660),(d*0.85,620),(d,560)]
    v=loup_voix([(0,s),(a,top*0.95),(a+0.6,top),(d*0.8,top*0.97),(d,top*0.62)],d,[f1,f2],[(0,0),(0.12,0.85),(a,1),(d*0.7,0.9),(d*0.92,0.55),(d,0)],breathy=0.14,sub=0.1)
    ouvert=interp_curve([(0,1),(a,1),(a+0.7,0),(d,0)],len(v))   # gueule grande ouverte : le « A » est clair, riche en harmoniques
    return v+bp(v,600,1700)*2.5*ouvert
def grognement(i):
    d=rng.uniform(0.9,1.6); f=rng.uniform(75,105)
    return loup_voix([(0,f),(d*0.5,f*1.15),(d,f*0.9)],d,[[(0,420)],[(0,950)]],[(0,0),(0.12,1),(d*0.7,0.9),(d,0)],breathy=0.6,rough=0.35,sub=0.4)
def aboiement(i):
    d=rng.uniform(0.18,0.28); f=rng.uniform(380,460)
    v=loup_voix([(0,f*0.8),(0.03,f*1.2),(d,f*0.6)],d,[[(0,550),(d,450)],[(0,1150),(d,950)]],[(0,0),(0.012,1),(d*0.4,0.8),(d,0)],breathy=0.5,rough=0.15)
    return mix(int(0.4*SR),(hp(breath(0.05,900,1800),300),0,0.4),(v,0.01,1))
def gemissement(i):
    d=rng.uniform(0.5,0.9); f=rng.uniform(700,900)
    return loup_voix([(0,f),(d*0.3,f*1.08),(d,f*0.75)],d,[[(0,500)],[(0,1300)]],[(0,0),(0.05,1),(d,0)],breathy=0.35)
def jappement(i):
    # le « kaï » d'un canidé touché : très aigu, net, qui retombe vite ; souvent un second plus court ; peu de souffle
    d=rng.uniform(0.17,0.23); f=rng.uniform(780,900)
    y=loup_voix([(0,f*0.92),(0.025,f),(d*0.6,f*0.72),(d,f*0.5)],d,[[(0,760),(d,600)],[(0,1800),(d,1500)]],[(0,0),(0.004,1),(d*0.7,0.65),(d,0)],breathy=0.06,rough=0.0)
    return y
def douleur(i):
    # touché, le loup grogne : le coup sourd sur la fourrure, puis un grognement bref, rauque et serré
    n=int(0.9*SR)
    coup=mix(int(0.2*SR),(lp(burst(0.035,450),220),0,1.0),(lp(pick(SOFT),400),0,0.5))
    poil=grains(bp(LEAF,800,4000),n,5,(0.01,0.03),0.12,spread=0.03,pitch=(0.5,0.7))
    dd=rng.uniform(0.4,0.65); f=rng.uniform(95,125)
    g=loup_voix([(0,f*1.2),(0.06,f*1.35),(dd*0.6,f*1.1),(dd,f*0.85)],dd,[[(0,520),(dd,430)],[(0,1100),(dd,950)]],[(0,0),(0.03,1),(dd*0.6,0.85),(dd,0)],breathy=0.5,rough=0.4,sub=0.45)
    return mix(n,(coup,0,1),(poil,0,1),(g,rng.uniform(0.02,0.05),1.1))
def morsure(i):
    n=int(0.6*SR); clack=hp(burst(0.006,9000),2500)*1.2   # les mâchoires qui claquent
    return mix(n,(lp(pick(WHOOSH),2500),0,0.25),(grognement(i)[:int(0.35*SR)],0.0,0.6),(clack,0.12,1),(hp(burst(0.004,8000),3000),0.135,0.6))
def pattes(i):
    n=int(0.5*SR); o=np.zeros(n)
    for k,t in enumerate([0,0.09,0.2,0.29]):   # quatre pattes : coussinets sourds, griffes qui touchent
        o=mix(n,(o,0,1),(lp(pick(SOFT),300)*0.6,t+rng.uniform(0,0.01),1),(lp(hp(burst(0.003,7000),2500),6000)*0.07,t+0.006,1),(grains(hp(LEAF,2500),n,2,(0.01,0.02),0.12,spread=0.02),t,1))
    return o
def respiration(i):
    n=int(1.6*SR); return mix(n,(breath(0.55,600,1200,1,True),0,0.5),(breath(0.6,650,1250),0.7,0.7))
LOUP={'idle':[respiration]*4,'alert':[aboiement,aboiement,grognement],'attack':[morsure]*4,'pain':[douleur]*5,'death':[gemissement]*2,'move':[pattes]*6,'special':[hurlement]*5}
# ——— GOLEM DE CRISTAL : roche qui frotte, cristaux qui vibrent, impacts lourds
def cristaux(n,count,base=None,t0=0,spread=1.0,amp=0.2):
    o=np.zeros(n)
    for _ in range(count):
        b=base or rng.choice([659.3,784,987.8,1174.7,1318.5]); f=b*rng.uniform(0.995,1.005)
        o=mix(n,(o,0,1),(modal([f,f*2.76,f*5.40],[rng.uniform(0.8,1.8),0.6,0.3],[1,0.4,0.15],2.0),t0+rng.uniform(0,spread),amp*rng.uniform(0.4,1)))
    return o
def frottement(d,amp=1.0):
    n=int(d*SR); g=sum(grains(lp(x,2500),n,int(40*d),(0.03,0.09),0.3,spread=d,pitch=(0.45,0.7)) for x in (pick(CRUMB),pick(GRAV)))
    return lp(g,1800)*amp
def golem_pas(i):
    n=int(1.4*SR); thud=modal([rng.uniform(45,60),rng.uniform(95,120),rng.uniform(170,210)],[0.25,0.18,0.12],[1,0.5,0.3],0.6)
    return mix(n,(thud,0,1),(resample(pick(STONE),0.55),0,0.6),(grains(pick(GRAV),n,8,(0.02,0.05),0.25,t0=0.02,spread=0.2),0,1),(cristaux(n,3,t0=0.01,spread=0.15,amp=0.06),0,1))
def golem_idle(i):
    n=int(2.5*SR); return mix(n,(frottement(2.4),0,0.7),(cristaux(n,4,spread=2.0,amp=0.08),0,1))
def golem_alert(i):
    n=int(2.2*SR); sw=modal([196,293.7,392,587.3],[2,1.8,1.5,1.2],[1,0.7,0.6,0.4],2.2)*np.minimum(1,T(2.2)/0.5)   # les cristaux entrent en résonance
    return mix(n,(frottement(1.5,1.0),0,0.8),(sw,0.2,0.25),(cristaux(n,6,t0=0.3,spread=1.0,amp=0.12),0,1))
def golem_attack(i):
    n=int(0.8*SR); prep=frottement(0.45,1.0)   # la préparation : le bras se lève (audible pour anticiper), puis l'air déplacé
    sw=lp(resample(pick(WHOOSH),0.5),1200)
    return mix(n,(prep,0,0.7),(sw,0.38,0.9))
def golem_impact(i):
    n=int(1.0*SR); imp=modal([40,72,118],[0.5,0.35,0.25],[1,0.6,0.4],0.9)
    return mix(n,(imp,0,1.2),(resample(pick(ROCK),0.6),0,0.6),(grains(pick(GRAV),n,14,(0.02,0.06),0.3,t0=0.04,spread=0.5),0,1))
def golem_pain(i):
    n=int(1.5*SR); return mix(n,(resample(pick(CRACK),0.55),0,1),(cristaux(n,5,t0=0.0,spread=0.12,amp=0.25),0,1),(frottement(0.4),0.05,0.5))
def golem_death(i):
    n=int(5*SR); col=sum(mix(n,(golem_pas(k),t,0.8)) for k,t in enumerate([0,0.35,0.9,1.3]))
    return mix(n,(frottement(1.2),0,0.8),(col,0.3,1),(cristaux(n,14,t0=0.5,spread=2.0,amp=0.18),0,1),(grains(pick(CRUMB),n,40,(0.03,0.08),0.25,t0=0.6,spread=2.8,pitch=(0.6,1.0)),0,1))*np.minimum(1,np.exp(-(T(5)-3)/0.8))
def golem_special(i):
    n=int(3*SR); return cristaux(n,10,spread=2.2,amp=0.2)
GOLEM={'idle':[golem_idle]*4,'alert':[golem_alert]*3,'attack':[golem_attack]*4,'attack_impact':[golem_impact]*4,'pain':[golem_pain]*4,'death':[golem_death]*2,'move':[golem_pas]*6,'special':[golem_special]*3}
def main():
  files=[]
  for name,bank,lvl in [('wolf',LOUP,-8),('golem',GOLEM,-6)]:
      rng.bit_generator.state=np.random.default_rng({'wolf':4101,'golem':4202}[name]).bit_generator.state  # chaque créature son tirage : en refaire une ne change pas l'autre
      for ev,fs in bank.items():
          for i,f in enumerate(fs): files.append(save(f'creature_{name}_{ev}_{i+1:02d}',f(i),lvl-(6 if ev in('move','idle') else 0)))
  print(len(files))
if __name__=='__main__': main()
