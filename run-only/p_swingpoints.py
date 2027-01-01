import math,numpy as np
R=1.0
# points: along the duct every 0.1, 15 x 15 over the section outside the wall layers, in mirrored pairs
L1,A,L2=1.,R*math.pi/2,3.; S=np.arange(.5,L1+A+L2-.3,.1); E=np.linspace(-.35,.35,15); s,e,z=(a.ravel() for a in np.meshgrid(S,E,E,indexing='ij')); th=np.clip((s-L1)/R,0,math.pi/2); r=R-e
x=np.where(s<L1,s,L1+r*np.sin(th)); y=np.where(s<L1,e,R-r*np.cos(th))+np.maximum(s-L1-A,0); Q=np.stack([x,y,z+.5],1); M=Q*[1,1,-1]+[0,0,1]
def at(tree,X,U,q,skip=0):   # a straight line fitted to the nearest 16 cells
    d,i=tree.query(q,16+skip); i=i[:,skip:]; d=d[:,skip:]; w=1/(d+1e-9); B=np.concatenate([np.ones(i.shape+(1,)),X[i]-q[:,None]],2)*w[...,None]; Y=U[i]*w[...,None]
    return np.stack([np.linalg.lstsq(b,v,rcond=None)[0][0] for b,v in zip(B,Y)])
def apart(a,b): d=np.linalg.norm(a-b*[1,1,-1],axis=1); k=d.argmax(); return (d**2).mean()**.5,d[k],s[k]-L1
