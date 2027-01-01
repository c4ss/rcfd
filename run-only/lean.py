# the full bend in bricks from three starts: no flow across, the saved run, and a flow across of +5 % and -5 % of the inlet speed.
# Does it lean to the side it was pushed to, and is the one the mirror image of the other? usage: lean.py <n> <iterations> <exe>
import sys
n,its,exe=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]
src=open('swing.py').read(); i,j=src.index('R=1.0;'),src.index("os.makedirs('out'"); sys.argv=['x','hex',str(n),str(its),exe]; exec(src[:i]+src[i:j])
print(bend.make(n,R,kind,'duct.msh',bend.heights(2e-4,1.25,.12)),flush=True); C=bend.CASE.format(key='',turb=''); V='velocity = [0.5, 0.0, 0.0]'; assert C.count(V)==1
T=np.stack([np.where(s<L1,1,np.cos(th)),np.where(s<L1,0,np.sin(th)),0*s],1); F={}
for w in(0.0,0.05,-0.05):
    d='w%+.2f'%w if w else 'saved'
    if w: open('case.toml','w').write(C.replace(V,'velocity = [0.5, 0.0, %r]'%w)); go(its,d)
    l=loss(d); X,U=load(d+'/solution.vtu'); tree=cKDTree(X); a,b=at(tree,X,U,Q),at(tree,X,U,M); F[w]=(a,b); g=s>L1+A
    # lean: the speed along the duct at z > 0.5 less that at z < 0.5, behind the bend; changes its sign in the mirror image
    up=Q[:,2]>.5; along=(a*T).sum(1); e=l[-300:]
    print('RESULT start %+.2f'%w,'loss %.5f (%.5f to %.5f)'%(sum(e)/len(e),min(e),max(e)),'from its own mirror image rms %.4f largest %.4f at %.1f'%apart(a,b),'lean behind the bend %+.4f, flow across %+.4f'%(along[up&g].mean()-along[~up&g].mean(),a[g,2].mean()),'every 200:',[round(v,4) for v in l[::200]],flush=True)
for p,q in((.05,-.05),(0.,.05),(0.,-.05)):
    print('RESULT start %+.2f against %+.2f: the same rms %.4f, mirrored rms %.4f'%(p,q,((F[p][0]-F[q][0])**2).sum(1).mean()**.5,((F[p][0]-F[q][1]*[1,1,-1])**2).sum(1).mean()**.5))
