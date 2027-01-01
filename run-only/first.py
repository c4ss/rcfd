# F-1813 (ADR 1869) part A: what a step in time spends its time on, with and without wall layers. usage: first.py <exe>
import sys,os,math,subprocess,time,threading,collections
import full,json
exe=os.path.abspath(sys.argv[1]); T=os.environ.get('T','4'); CAP=float(os.environ.get('CAP','1200')); ITS=int(os.environ.get('ITS','300')); R=1.; hs=full.heights(2e-4,1.25,.12)
def say(*a): print('RESULT',*a,flush=True)
def kind(w): f=w.split(':')[0]; return {'sst.rs:682':'k','sst.rs:723':'omega'}.get(w) or ('pressure' if f=='pressure.rs' else 'momentum' if f in('pimple.rs','simple.rs') else w)
SEEN={}
def field(name):
    import re,hashlib
    try: t=open(name+'/solution.vtu').read()
    except OSError: return None
    return [hashlib.sha256(re.search(r'<DataArray[^>]*Name="%s"[^>]*>(.*?)</DataArray>'%k,t,re.S).group(1).encode()).hexdigest()[:16] for k in('U','p')]
def run(name,text,cells,*more,f13='',T=T):
    os.environ['F13']=f13
    open(name+'.toml','w').write(text); t0=time.time(); L=[]; other=[]
    p=subprocess.Popen([exe,'run',name+'.toml','--out',name,'--threads',T,'--quiet',*map(str,more)],stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,bufsize=1)
    killer=threading.Timer(CAP,p.kill); killer.start()
    for l in p.stderr:
        t=time.time()-t0
        if l.startswith('T13 '): L.append((t,l.split()[1:]))
        else: other.append(l)
    rc=p.wait(); killer.cancel(); sec=time.time()-t0
    with open(name+'.log','w') as o: o.writelines('%.3f %s\n'%(t,' '.join(q)) for t,q in L); o.writelines(other)
    ends=[t for t,q in L if q[0]=='end']
    say('==',name,cells,'cells, exit',rc,'after %.1f s,'%sec,len(ends),'steps or iterations ended',''.join(other)[-300:] if rc not in(0,5,8) else '')
    if not L: return
    # setups belong to the solve that follows them
    sol=collections.defaultdict(list); setup=0.; lev=None
    for t,q in L:
        if q[0]=='setup': setup+=float(q[2]); lev=' '.join(q[4:]) if q[1]=='amg' else lev
        elif q[0]=='solve': sol[kind(q[1])].append((q[2],float(q[4]),int(q[5]),int(q[6]),float(q[7]),float(q[8]),q[9]=='true',float(q[10]),setup,t,q[1])); setup=0.
    first=L[0][0]; span=sec-first if rc not in(0,5,8) else ends[-1]-first; n=max(len(ends),1); named=0
    say(name,'from the first solve to the end %.1f s, %.3f s each, %.0f cells a second'%(span,span/n,cells*n/span),'(no step ended)' if not ends else '')
    for k,v in sol.items():
        s,u=sum(a[1] for a in v),sum(a[8] for a in v); named+=s+u; it=sorted(a[2] for a in v); cap=[a for a in v if a[2]>=a[3] and not a[6]]; bad=[a for a in v if not a[6]]; red=sorted(a[5]/a[4] if a[4] else 0 for a in v); per=s/max(sum(it),1)/cells
        say(name,k,v[0][0],'solves',len(v),'| seconds %.1f = %.0f %%, set-up %.1f'%(s,100*(s+u)/span,u),'| iterations least %d median %d most %d of %d allowed'%(it[0],it[len(it)//2],it[-1],v[0][3]),'| at the cap',len(cap),'not converged',len(bad),'| wanted %.0e, reached median %.1e worst %.1e'%(v[0][7],red[len(red)//2],red[-1]),'| ns per cell and iteration %.0f'%(per*1e9),'| from',sorted({a[10] for a in v}))
    say(name,'named %.0f %%, not in a solve %.1f s'%(100*named/span,span-named),'| levels of the multigrid',lev)
    lev=collections.defaultdict(lambda:[0,0,0,0,0.,'']); nb=0
    for t,q in L:
        if q[0]=='level':
            l=int(q[1]); nb+=l==0; e=lev[l]; e[0]+=1; e[1]+=int(q[2]); e[2]+=int(q[3]); e[3]+=int(q[5]); e[4]+=float(q[6]); e[5]=q[4]
    fine=lev[0][3] if lev else 0
    for l in sorted(lev):
        e=lev[l]; below=lev[l+1][4] if l+1 in lev else 0.; say(name,'level',l,'cells %.0f entries %.0f in tiles %s'%(e[1]/e[0],e[2]/e[0],e[5]),'| visits %d = %.1f a cycle'%(e[3],e[3]/max(fine,1)),'| own seconds %.2f'%(e[4]-below))
    zer=collections.defaultdict(lambda:[0,0])
    for t,q in L:
        if q[0]=='zeros': z=zer[int(q[1])]; z[0]+=int(q[2]); z[1]+=int(q[3])
    if zer: say(name,'exact zeros by level:',' | '.join('%d: %.1f %%'%(l,100*z[1]/max(z[0],1)) for l,z in sorted(zer.items())),'| from level 1 on %.1f %%'%(100*sum(z[1] for l,z in zer.items() if l)/max(sum(z[0] for l,z in zer.items() if l),1)))
    its=[a[2] for a in sol.get('pressure',[])]; SEEN[name]=(its,field(name)); ref=SEEN.get({'D':'D0_','S':'S1_','E':'E0_'}.get(name[0],'-')+name[-1])
    if ref: say(name,'against the first with this multigrid: iterations of the pressure','equal' if its==ref[0] else 'DIFFER','| velocity and pressure as written','equal' if field(name)==ref[1] and ref[1] else 'DIFFER')
    try: say(name,'pressure at the inlet by step',['%.9g'%v for v in json.load(open(name+'/monitors.json'))['series']['p']['y']])
    except Exception as x: say(name,'no pressure:',x)
    for k,v in sol.items(): print(name,k,'first 12: it/start/end/s',' | '.join('%d %.1e %.1e %.2f'%(a[2],a[4],a[5],a[1]) for a in v[:12]),flush=True)
STEADY=full.CASE
def timed(text,dt,keys='',laminar=False):
    a=text.split('\n'); i=a.index('[solver]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('['))
    a[i+1:j]=['algorithm = "pimple"','time_scheme = "bdf2"','n_outer = 2','dt = %g'%dt,'end_time = 1000.0','linear_upwind_gradient = "point_neighbours"','linear_upwind_limiter = "barth_jespersen"','alpha_u = 1.0']+keys.split('\n')
    if laminar: a=[q for q in a if not q.startswith('turbulence_')]; i=a.index('[turbulence]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('[')); del a[i:j]
    return '\n'.join(a)
LOOSE='momentum_rel_tol = 1e-3\npressure_rel_tol = 1e-3'
OFF='pressure_lag_check = "off"'
def coupled(text):
    a=text.replace('nu = 1e-5','nu = 1e-3').split('\n'); i=a.index('[solver]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('['))
    a[i+1:j]=['algorithm = "coupled"','alpha_u = 0.9','max_iterations = 4000']
    a=[q for q in a if not q.startswith('turbulence_')]; i=a.index('[turbulence]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('[')); del a[i:j]
    return '\n'.join(a)
for m,n,h in(('L',4,hs),('N',21,[])):
    made=full.make(n,R,'hex','duct.msh',h); cells=made[0][5]; st=STEADY.format(key='',turb='')
    for name,f in(('S0',''),('S1','a'),('S2','az'),('Sagain','')): run(name+'_'+m,st,cells,'--max-iterations',100,f13=f)
    for name,f in(('E0',''),('E1','z'),('Eagain','')): run(name+'_'+m,coupled(st),cells,'--max-iterations',20,f13=f)
