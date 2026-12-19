import sys; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from synth import *
from proto_materiaux import pick, SOFT, STONE, LEAF, KNOCK, CRUMB
WHOOSH=recs('whoosh')
def chirp(f0s,durs,amp=1.0,harm=(1,0.12,0.04)):
    """syllabe d'oiseau : sifflement dont la hauteur suit une courbe, quelques harmoniques faibles"""
    out=[]
    for f,d in zip(f0s,durs):
        n=int(d*SR); fc=interp_curve([(0,f[0]),(d,f[1])] if len(f)==2 else [(i*d/(len(f)-1),v) for i,v in enumerate(f)],n)
        ph=2*np.pi*np.cumsum(fc)/SR; e=np.sin(np.pi*np.linspace(0,1,n))**1.2
        out.append(sum(h*np.sin(k*ph) for k,h in enumerate(harm,1))*e)
        out.append(np.zeros(int(rng.uniform(0.02,0.06)*SR)))
    return np.concatenate(out)*amp
def merle():   # flûté, phrases variées dans le médium
    syl=[]; 
    for _ in range(rng.integers(4,8)):
        a=rng.uniform(1500,2600); syl.append(([a,a*rng.uniform(0.85,1.2),a*rng.uniform(0.9,1.1)],rng.uniform(0.08,0.22)))
    return chirp([s[0] for s in syl],[s[1] for s in syl])
def pinson():  # trille descendant puis fioriture
    n=rng.integers(8,13); fs=[[4200-k*150,3900-k*150] for k in range(n)]
    return np.concatenate([chirp(fs,[0.045]*n),chirp([[3000,4800,2600]],[0.18])])
def mesange():  # « ti-tu ti-tu »
    return np.concatenate([chirp([[5200,5000],[3400,3300]],[0.09,0.11]) for _ in range(rng.integers(3,6))])
def troglodyte():  # trille rapide et aigu
    n=rng.integers(18,30); return chirp([[rng.uniform(5000,7000),rng.uniform(4500,6500)] for _ in range(n)],[0.025]*n)
def place(sig,dist,pan):
    """distance : plus loin = plus faible, moins d'aigus, un peu d'écho des arbres"""
    s=lp(sig,9000/(1+dist/25))*(1/(1+dist/8)); echo=np.concatenate([np.zeros(int(0.045*SR)),lp(s,3000)*0.25])
    s=pad(s,len(echo))+echo; a=(pan+1)*np.pi/4; return np.vstack([s*np.cos(a),s*np.sin(a)])
def foret_jour(dur=64.0,xf=4.0):
    D=dur+xf; n=int(D*SR); t=np.arange(n)/SR
    gust=0.55+0.45*np.convolve(rng.standard_normal(int(D*4)+400),np.hanning(80),'same')[:int(D*4)]; gust=np.interp(t,np.linspace(0,D,len(gust)),(gust-gust.min())/(np.ptp(gust)+1e-9))
    wind=np.vstack([bp(rng.standard_normal(n),120,700) for _ in range(2)])*(0.25+0.75*gust)*0.35
    leaves=np.vstack([hp(grains(LEAF,n,int(D*60),(0.02,0.08),0.5,spread=D,pitch=(0.8,1.4)),1500) for _ in range(2)])*gust**1.5*0.35
    st=np.zeros((2,n))
    singers=[(merle,rng.uniform(15,40)),(pinson,rng.uniform(20,45)),(mesange,rng.uniform(12,30)),(troglodyte,rng.uniform(25,50))]
    for f,dist in singers:   # chaque chanteur à sa place, chante par intervalles irréguliers
        pan=rng.uniform(-0.9,0.9); tt=rng.uniform(0,6)
        while tt<D-4:
            s=place(f(),dist*rng.uniform(0.85,1.15),pan+rng.uniform(-0.1,0.1)); i=int(tt*SR); m=min(s.shape[1],n-i); st[:,i:i+m]+=s[:,:m]; tt+=rng.uniform(4,14)
    for _ in range(2):   # un pic-vert au loin
        tt=rng.uniform(5,D-8); dr=np.zeros(int(1.2*SR)); k=0; per=rng.uniform(0.05,0.065)
        while k*per<1.1: dr=mix(len(dr),(dr,0,1),(lp(pick(KNOCK),2200)*(1-k*per/1.3),k*per,1)); k+=1
        s=place(dr,45,rng.uniform(-0.8,0.8)); i=int(tt*SR); st[:,i:i+s.shape[1]]+=s*0.6
    for _ in range(3):   # une mouche passe
        tt=rng.uniform(3,D-5); d=rng.uniform(1.2,2.2); m=int(d*SR); f=rng.uniform(170,230)*(1+0.03*np.sin(2*np.pi*rng.uniform(5,9)*np.arange(m)/SR))
        z=np.sign(np.sin(2*np.pi*np.cumsum(f)/SR)); z=bp(z,200,3000)*np.sin(np.pi*np.linspace(0,1,m))**2*0.03
        pan=np.linspace(rng.uniform(-1,0),rng.uniform(0,1),m); a=(pan+1)*np.pi/4; i=int(tt*SR); st[:,i:i+m]+=np.vstack([z*np.cos(a),z*np.sin(a)])
    x=wind+leaves+st*0.5
    # raccord parfait : les xf dernières secondes se fondent dans le début
    N=int(dur*SR); X=int(xf*SR); w=np.sin(np.linspace(0,np.pi/2,X))
    y=x[:,:N].copy(); y[:,:X]=x[:,:X]*w+x[:,N:N+X]*np.cos(np.linspace(0,np.pi/2,X))
    return y/np.abs(y).max()*10**(-12/20)
# ——— TÉLÉKINÉSIE : technologie ancienne, cristal, pierre et souffle ; jamais un laser
def chord(fs,d,amp,detune=0.0015):
    t=T(d); return sum(a*np.sin(2*np.pi*f*t*(1+detune*rng.uniform(-1,1))+rng.uniform(0,6)) for f,a in zip(fs,amp))
BASE=[146.8,220.0,293.7,440.0,587.3,880.0]
def tk_activate(i):
    d=1.1; t=T(d); sw=np.minimum(1,t/0.6)**2
    tone=chord(BASE,d,[0.5,0.4,0.3,0.2,0.12,0.06])*sw*np.exp(-np.maximum(0,t-0.8)/0.3)
    air=hp(lp(rng.standard_normal(len(t)),2500),300)*sw*0.15
    return mix(len(t),(tone,0,0.6),(air,0,1),(modal([1760,2637],[0.8,0.6],[0.3,0.2],1.0),0.55,0.15))
def tk_charge(i):
    d=1.6; t=T(d); r=np.minimum(1,t/d); trem=1+0.5*np.sin(2*np.pi*np.cumsum(interp_curve([(0,4),(d,14)],len(t)))/SR)
    tone=chord([f*(1+0.06*r[-1]) for f in BASE],d,[0.5,0.45,0.35,0.25,0.15,0.08])*r*trem*0.5
    return mix(len(t),(tone,0,1),(lp(grains(pick(CRUMB),len(t),12,(0.03,0.08),0.2,spread=d,pitch=(0.5,0.8)),1500),0,0.6))
def tk_loop(i):
    d=4.0; t=T(d)   # boucle de 4 s : toutes les fréquences font un nombre entier de tours → raccord sans clic
    fs=[round(f*d)/d for f in BASE]+[round(441.5*d)/d]   # 440 et 441,5 battent doucement
    tone=sum(a*np.sin(2*np.pi*f*t) for f,a in zip(fs,[0.5,0.4,0.3,0.25,0.1,0.05,0.2]))
    am=1+0.15*np.sin(2*np.pi*0.5*t)
    N=len(t); X=int(0.5*SR); nz=bp(rng.standard_normal(N+X),300,2500); noise=nz[:N].copy(); noise[:X]=nz[:X]*np.sin(np.linspace(0,np.pi/2,X))+nz[N:N+X]*np.cos(np.linspace(0,np.pi/2,X))
    return tone*am*0.5+noise*0.05
def tk_release(i):
    d=1.0; return mix(int(d*SR),(resample(pick(WHOOSH),rng.uniform(0.7,0.9)),0,1),(chord(BASE[2:],0.6,[0.3,0.2,0.15,0.1])*np.exp(-T(0.6)/0.15),0,0.6))
def tk_impact(i):
    n=int(1.2*SR); return mix(n,(lp(pick(SOFT),400),0,1),(resample(pick(STONE),0.7),0,0.6),(modal([880,1318.5,1760],[0.9,0.7,0.5],[0.3,0.2,0.15],1.0),0.005,0.25))
def tk_end(i):
    d=0.9; t=T(d); return chord(BASE[:4],d,[0.5,0.4,0.3,0.2])*np.exp(-t/0.3)*0.6
def tk_fail(i):
    d=0.7; t=T(d); f=interp_curve([(0,293.7),(d,180)],len(t)); s=np.sin(2*np.pi*np.cumsum(f)/SR)*(rng.random(len(t))>0.35)   # l'énergie qui manque : un son qui hoquette et retombe
    return lp(s,1200)*np.exp(-t/0.25)*0.6+pad(hp(burst(0.2,3000),800),len(t))*0.1
def main():
    files=[save('amb_foret_temperee_jour_01',foret_jour(),stereo=True)]
    for ev,f,c in [('activate',tk_activate,3),('charge',tk_charge,3),('loop',tk_loop,1),('release',tk_release,3),('impact',tk_impact,3),('end',tk_end,3),('fail',tk_fail,3)]:
        for i in range(c):
            x=f(i); files.append(save(f'power_ether_telekinesis_{ev}_{i+1:02d}',x,-10,raw=False) if ev!='loop' else save(f'power_ether_telekinesis_loop_{i+1:02d}',x/np.abs(x).max()*10**(-14/20),raw=True))
    print(len(files))
if __name__=='__main__': main()
