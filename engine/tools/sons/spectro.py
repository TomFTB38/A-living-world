import sys, subprocess, numpy as np, matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
files=sys.argv[2:]; out=sys.argv[1]; n=len(files); cols=4; rows=(n+cols-1)//cols
fig,ax=plt.subplots(rows,cols,figsize=(4*cols,2.6*rows))
for a,f in zip(np.ravel(ax),files):
    x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-ac','1','-f','f32le','-'],capture_output=True).stdout,np.float32)
    a.specgram(x+1e-7,NFFT=1024,Fs=48000,noverlap=768,cmap='magma',vmin=-130); a.set_ylim(0,12000); a.set_title(f.split('/')[-1][:-4],fontsize=8); a.tick_params(labelsize=6)
for a in np.ravel(ax)[n:]: a.axis('off')
plt.tight_layout(); plt.savefig(out,dpi=70)
