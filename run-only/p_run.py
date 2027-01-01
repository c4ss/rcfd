# F-1789 (ADR 1845): the full bend in bricks. usage: run.py <search|time> <n> <exe> ; search: steady states, the half model and the
# unevenness of the program; time: the run in time from search's state, then the same with half the step.
import sys,os,re,json,math,subprocess,shutil,time,numpy as np
from scipy.spatial import cKDTree
import p_full as full,p_half as half
what,n,exe=sys.argv[1],int(sys.argv[2]),os.path.abspath(sys.argv[3]); T=os.environ.get('T','4'); SCALE=float(os.environ.get('SCALE','1')); R,L1,A,L2=1.,1.,math.pi/2,3.; hs=full.heights(2e-4,1.25,.12)
def say(*a): print('RESULT',*a,flush=True)
def go(case,out,*more):
    t=time.time(); r=subprocess.run([exe,'run',case,'--out',out,'--threads',T,'--quiet',*map(str,more)],capture_output=True,text=True); open(out+'.log','w').write(r.stdout+r.stderr); dt=time.time()-t
    print(out,'exit',r.returncode,'%.0f s'%dt,(r.stdout+r.stderr)[-600:] if r.returncode not in(0,5,8) else '',flush=True); return r.returncode,dt
def series(d,k): return json.load(open(d+'/monitors.json'))['series'][k]['y']
def arr(t,name):
    m=re.search(r'<DataArray[^>]*Name="%s"[^>]*>(.*?)</DataArray>'%name,t,re.S); return np.array(m.group(1).split(),float)
def load(d):
    t=open(d+'/solution.vtu').read(); P=arr(t,'Points').reshape(-1,3); c=arr(t,'connectivity').astype(int); o=arr(t,'offsets').astype(int)
    return np.add.reduceat(P[c],np.r_[0,o[:-1]])/np.diff(np.r_[0,o])[:,None],arr(t,'U').reshape(-1,3)
def places(X):
    x,y,z=X.T; th=np.clip(np.arctan2(x-L1,R-y),0,A); s=np.where(x<L1,x,np.where(y<R,L1+th*R,L1+A+(y-R))); e=np.where(x<L1,y,np.where(y<R,R-np.hypot(x-L1,R-y),R-(x-L1))); return s,e,(abs(e)<.38)&(abs(z-.5)<.38)
PARTS=((0,1,'before'),(1,1+A/2,'bend, first half'),(1+A/2,1+A,'bend, second half'),(1+A,1.5+A,'0 to 0.5 behind'),(1.5+A,2+A,'0.5 to 1'),(2+A,3+A,'1 to 2'),(3+A,4.1+A,'2 to 3'))
rms=lambda d:float((d**2).sum(1).mean()**.5) if len(d) else float('nan')
def mirror(X):
    d,j=cKDTree(X).query(X*[1,1,-1]+[0,0,1]); assert d.max()<1e-9,d.max(); return j
def lean(X,U):   # speed along the duct behind the bend: there it is the second component
    s,_,c=places(X); g=c&(s>L1+A); up=X[:,2]>.5; return U[g&up,1].mean()-U[g&~up,1].mean()
def steady(case,d,stops):   # one run, stopped and continued; keeps the field of every stop
    prev=None; F={}; loss=[]; res=[]
    for k in stops:
        o='%s_%d'%(d,k); rc,_=go(case,o,'--max-iterations',k,'--checkpoint',o+'.rcfd',*(['--continue-from',prev] if prev else [])); prev=o+'.rcfd'; done=(k-(stops[stops.index(k)-1] if stops.index(k) else 0))
        l=[2*v for v in series(o,'p')]; r=series(o,'res_u'); loss+=l if len(l)<=done else l[-done:]; res+=r if len(r)<=done else r[-done:]; F[k]=load(o)
        if rc==0: print(d,'at rest after',len(loss),flush=True); break
        if rc not in(0,5,8): sys.exit(1)
    return F,loss,res,prev
TIGHT='momentum_rel_tol = 1e-6\nmomentum_max_iter = 1000\npressure_rel_tol = 1e-6\npressure_max_iter = 2000\n'
if what=='search':
    print('full',full.make(n,R,'hex','duct.msh',hs)); open('full.toml','w').write(full.CASE.format(key='',turb='')); open('tight.toml','w').write(full.CASE.format(key=TIGHT,turb=''))
    if '--uneven' in sys.argv:
        for c in('full','tight'):
            F,_,_,_=steady(c+'.toml','u_'+c,[1,10,50,200])
            for k,(X,U) in F.items(): say(n,'unevenness',c,'after',k,'rms %.3e largest %.3e'%(rms((U-U[mirror(X)]*[1,1,-1])/2),abs(U-U[mirror(X)]*[1,1,-1]).max()/2))
    q=lambda k:max(3,round(k*SCALE)); F,l,r,last=steady('full.toml','s',[q(3400),q(3700),q(4000)]); w=l[-q(1000):]; m=sum(w)/len(w); swing=(max(w)-min(w))/m; res=float(np.median(r[-q(1000):]))
    say(n,'steady loss, last 1000: mean %.5f (%.5f to %.5f, swing %.2f %%), median res_u %.1e, iterations %d'%(m,min(w),max(w),100*swing,res,len(l)),'every 200:',[round(v,4) for v in l[::200]])
    ok=len(F)==3 and res>1e-3 and swing>=.003; X=F[max(F)][0]; s,e,c=places(X); j=mirror(X); ks=sorted(F)
    for a,b in zip(ks,ks[1:]):
        d=F[a][1]-F[b][1]; v=[rms(d[c&(s>=p)&(s<q_)]) for p,q_,_ in PARTS]; i=int(np.argmax(v)); g=c&(s>=PARTS[i][0])&(s<PARTS[i][1]); inn,out=rms(d[g&(e>0)]),rms(d[g&(e<0)]); a13=i in(2,3,4,5) and inn>out and v[0]<=.1*v[i]; ok&=a13
        say(n,'change',a,'to',b,{t:'%.1e'%x for (_,_,t),x in zip(PARTS,v)},'largest:',PARTS[i][2],'inner %.1e outer %.1e A1 to A3'%(inn,out),'held' if a13 else 'MISSED')
    import swingpoints as P
    tree=cKDTree(X); U=F[max(F)][1]; ap=P.apart(P.at(tree,X,U,P.Q),P.at(tree,X,U,P.M)); ok&=.13<=ap[0]<=.38; say(n,'from the mirror image rms %.4f largest %.4f at %.1f (A4 0.13 to 0.38), lean %+.4f'%(*ap,lean(X,U)))
    print('half',half.make(n,R,'hex','duct.msh',hs)); open('half.toml','w').write(half.CASE.format(key='',turb='')); _,h,hr,_=steady('half.toml','h',[q(4000)]); h=h[-300:]; H=sum(h)/len(h); say(n,'half model loss %.5f (%.5f to %.5f) res_u %.1e'%(H,min(h),max(h),hr[-1]))
    full.make(n,R,'hex','duct.msh',hs); shutil.copy(last,'steady.rcfd'); json.dump({'n':n,'steady':m,'half':H,'taken':bool(ok)},open('search.json','w')); say(n,'taken for the run in time:',bool(ok))
elif what=='time':
    J=json.load(open('search.json')); P=L1+A+L2; C=full.CASE.replace('algorithm = "simplec"\n','algorithm = "pimple"\ntime_scheme = "bdf2"\nn_outer = 2\ndt = {dt!r}\nend_time = {end!r}\n')
    for a,b in(('alpha_u = 0.8\n','alpha_u = 1.0\n'),('max_iterations = 4000\n',''),('velocity_correction = "face_flux"\n',''),('tolerance_u = 1e-5\ntolerance_p = 1e-5\n','')): assert C.count(a)==1; C=C.replace(a,b)
    for i,(e,z) in enumerate((e,z) for e in(.25,-.25) for z in(.25,.75)): C+='[reports.q%d]\ntype = "probe"\nfield = "%s"\npoint = [%r, %r, %r]\n'%(i,os.environ.get('VY','uy'),L1+R-e,R+.5,z)
    S={}
    def leg(name,dt,passages,drop,frm,how):
        N=round(passages*P/dt); open(name+'.toml','w').write(C.format(key='',turb='',dt=dt,end=N*dt+(S.get('t',0) if how=='--continue-from' else 0)))
        rc,sec=go(name+'.toml',name,how,frm,'--checkpoint',name+'.rcfd','--checkpoint-every',500,*(['--max-elapsed',os.environ['CAP']] if 'CAP' in os.environ else [])); l=np.array([2*v for v in series(name,'p')])[-N:]; q=[np.array(series(name,'q%d'%i))[-N:] for i in range(4)]
        if rc not in(0,5,8): sys.exit(1)
        np.savez(name+'.npz',loss=l,q=q,dt=dt); k=round(drop*P/dt); u=l[k:]; say(name,'steps',len(l),'of',N,'%.2f s a step'%(sec/max(1,len(l))),'passages in the mean %.1f'%(len(u)*dt/P))
        if len(u)<20: return None
        for blocks,f in((10,2.262),(5,2.776)):
            b=np.array([v.mean() for v in np.array_split(u,blocks)]); x=b-b.mean(); corr=float((x[1:]*x[:-1]).sum()/(x**2).sum()) if (x**2).sum()>0 else 0
            if corr<=.5: break
        err=f*b.std(ddof=1)/blocks**.5; le=q[1]-q[0]; say(name,'mean %.5f error %.5f (%.2f %%) lowest %.5f highest %.5f'%(u.mean(),err,100*err/u.mean(),u.min(),u.max()),'blocks',blocks,[round(v,5) for v in b],'neighbours %.2f'%corr,'lean at the inner points %+.3f (%+.3f to %+.3f), changes of sign %d'%(le[k:].mean(),le[k:].min(),le[k:].max(),(np.diff(np.sign(le[k:]))!=0).sum())); return u.mean(),err
    dt=.4/n; p=float(os.environ.get('PASS','20'))
    t=leg('trial',dt,50*dt/P,0,'steady.rcfd','--restart-from'); B=leg('B',dt,p+3,3,'steady.rcfd','--restart-from')
    if B:
        m,e=B; say('T1 %.2f %%'%(100*e/m),'held' if e<=.005*m else 'MISSED','| T3 steady %.5f against %.5f: %+.2f %% (limit %.2f)'%(J['steady'],m,100*(J['steady']/m-1),1+100*e/m),'held' if abs(J['steady']-m)<=.01*m+e else 'MISSED','| T4 above the half model %+.2f %%'%(100*(m/J['half']-1)),'held' if m-J['half']>=.01*J['half']+e else 'MISSED')
        D=leg('C',dt/2,p/2+1,1,'B.rcfd','--restart-from')
        if D: say('T2 half the step %+.2f %%'%(100*(D[0]/m-1)),'held' if abs(D[0]-m)<=.005*m+e+D[1] else 'MISSED')
if what=='price':
    C=full.CASE.replace('algorithm = "simplec"\n','algorithm = "pimple"\ntime_scheme = "bdf2"\nn_outer = 2\ndt = {dt!r}\nend_time = {end!r}\n')
    for a,b in(('alpha_u = 0.8\n','alpha_u = 1.0\n'),('max_iterations = 4000\n',''),('velocity_correction = "face_flux"\n',''),('tolerance_u = 1e-5\ntolerance_p = 1e-5\n','')): assert C.count(a)==1; C=C.replace(a,b)
    for i,(e,z) in enumerate((e,z) for e in(.25,-.25) for z in(.25,.75)): C+='[reports.q%d]\ntype = "probe"\nfield = "%s"\npoint = [%r, %r, %r]\n'%(i,os.environ.get('VY','uy'),L1+R-e,R+.5,z)
    dt=.4/n; CC='[solver.consistent_correctors]\nenabled = true\n'; LOOSE='pressure_rel_tol = 1e-3\nmomentum_rel_tol = 1e-3\n'
    for name,key,old,new,tail in((('a','','','',''),) if 'ON' in os.environ else (('a','','','',''),('b','','','',CC),('c',LOOSE,'n_outer = 2\n','n_outer = 10\nouter_tolerance = 1e-3\n',''),('d',LOOSE,'n_outer = 2\n','n_outer = 10\nouter_tolerance = 1e-3\n',CC))):
        key+='' if 'ON' in os.environ else 'pressure_lag_check = "off"\n'
        c=C.format(key=key,turb='',dt=dt,end=1000*dt).replace(old,new) if old else C.format(key=key,turb='',dt=dt,end=1000*dt)
        if name in 'cd': c=c.replace('alpha_u = 1.0\n','alpha_u = 0.8\n')
        open('p_%s.toml'%name,'w').write(c+tail); t=time.time(); cap=float(os.environ.get('CAP','600'))
        try:
            r=subprocess.run([exe,'run','p_%s.toml'%name,'--out','p_'+name,'--threads',T,'--quiet','--restart-from','steady.rcfd','--max-steps',os.environ.get('STEPS','50'),'--max-elapsed',str(cap)],capture_output=True,text=True,timeout=1.5*cap); log=r.stdout+r.stderr; rc=r.returncode
        except subprocess.TimeoutExpired as x: log=str(x.stderr); rc='stopped'
        open('p_%s.log'%name,'w').write(log); sec=time.time()-t
        try: l=[2*v for v in series('p_'+name,'p')]; x='steps %d, %.2f s a step, 23 passages and half the step for 11: %.1f h, loss from %.4f to %.4f'%(len(l),sec/len(l),sec/len(l)*(23*(L1+A+L2)/dt+22*(L1+A+L2)/dt)/3600,min(l),max(l))
        except Exception as q: x='no step finished in %.0f s'%sec
        say(n,'price',name,'exit',rc,x,'|',' / '.join(v[:260] for v in log.splitlines() if re.search('lag check|error|diverg|solver\\.',v))[:600])
