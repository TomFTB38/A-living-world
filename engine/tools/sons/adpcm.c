/* Codeur IMA ADPCM (4 bits par échantillon) pour la banque de sons : lit des i16 sur l'entrée, écrit les blocs sur la sortie.
   Bloc de 2048 échantillons : prédicteur i16, index u8, octet nul, puis 1024 octets (deux échantillons par octet, le premier dans les 4 bits bas). */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
static const int STEP[89]={7,8,9,10,11,12,13,14,16,17,19,21,23,25,28,31,34,37,41,45,50,55,60,66,73,80,88,97,107,118,130,143,157,173,190,209,230,253,279,307,337,371,408,449,494,544,598,658,724,796,876,963,1060,1166,1282,1411,1552,1707,1878,2066,2272,2499,2749,3024,3327,3660,4026,4428,4871,5358,5894,6484,7132,7845,8630,9493,10442,11487,12635,13899,15289,16818,18500,20350,22385,24623,27086,29794,32767};
static const int IDX[16]={-1,-1,-1,-1,2,4,6,8,-1,-1,-1,-1,2,4,6,8};
int main(void){
  size_t cap=1<<20,n=0; int16_t*x=malloc(cap*2); size_t r;
  while((r=fread(x+n,2,cap-n,stdin))>0){ n+=r; if(n==cap){cap*=2; x=realloc(x,cap*2);} }
  int pred=0,index=0;
  for(size_t b=0;b<n;b+=2048){
    size_t m=n-b<2048?n-b:2048;
    pred=x[b]; /* chaque bloc repart du vrai échantillon : une erreur ne se propage pas */
    uint8_t h[4]={pred&255,(pred>>8)&255,(uint8_t)index,0}; fwrite(h,1,4,stdout);
    uint8_t byte=0;
    for(size_t i=0;i<m;i++){
      int step=STEP[index], diff=x[b+i]-pred, code=0;
      if(diff<0){code=8;diff=-diff;}
      int d=step>>3;
      if(diff>=step){code|=4;diff-=step;d+=step;} step>>=1;
      if(diff>=step){code|=2;diff-=step;d+=step;} step>>=1;
      if(diff>=step){code|=1;d+=step;}
      pred+= (code&8)?-d:d; if(pred>32767)pred=32767; if(pred<-32768)pred=-32768;
      index+=IDX[code]; if(index<0)index=0; if(index>88)index=88;
      if(i&1){byte|=code<<4; fputc(byte,stdout);} else byte=code;
    }
    if(m&1) fputc(byte,stdout);
  }
  return 0;
}
