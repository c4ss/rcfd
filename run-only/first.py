# F-1813 (ADR 1869) part A: what a step in time spends its time on, with and without wall layers. usage: first.py <exe>
import sys,os,math,subprocess,time,threading,collections
import full
exe=os.path.abspath(sys.argv[1]); T=os.environ.get('T','4'); CAP=float(os.environ.get('CAP','1200')); ITS=int(os.environ.get('ITS','300')); R=1.; hs=full.heights(2e-4,1.25,.12)
def say(*a): print('RESULT',*a,flush=True)
def kind(w): f=w.split(':')[0]; return {'sst.rs:682':'k','sst.rs:723':'omega'}.get(w) or ('pressure' if f=='pressure.rs' else 'momentum' if f in('pimple.rs','simple.rs') else w)
def run(name,text,cells,*more):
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
    for k,v in sol.items(): print(name,k,'first 12: it/start/end/s',' | '.join('%d %.1e %.1e %.2f'%(a[2],a[4],a[5],a[1]) for a in v[:12]),flush=True)
STEADY=full.CASE
def timed(text,dt,keys='',laminar=False):
    a=text.split('\n'); i=a.index('[solver]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('['))
    a[i+1:j]=['algorithm = "pimple"','time_scheme = "bdf2"','n_outer = 2','dt = %g'%dt,'end_time = 1000.0','linear_upwind_gradient = "point_neighbours"','linear_upwind_limiter = "barth_jespersen"','alpha_u = 1.0']+keys.split('\n')
    if laminar: a=[q for q in a if not q.startswith('turbulence_')]; i=a.index('[turbulence]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('[')); del a[i:j]
    return '\n'.join(a)
LOOSE='momentum_rel_tol = 1e-3\npressure_rel_tol = 1e-3'
for m,n,h in(('L',4,hs),('N',21,[])):
    made=full.make(n,R,'hex','duct.msh',h); print(m,made); cells=made[0][5]; st=STEADY.format(key='',turb=''); back=['--restart-from','A0_%s.rcfd'%m,'--max-steps',int(os.environ.get('STEPS','3'))]
    run('A0_'+m,st,cells,'--max-iterations',ITS,'--checkpoint','A0_%s.rcfd'%m)
    run('A1_'+m,timed(st,.1),cells,*back); run('A2_'+m,timed(st,.1,LOOSE),cells,*back)
    if m=='L': run('A3_L',timed(st,.01),cells,*back); 
    if m=='L':   # a laminar run cannot start from a turbulent state: it gets a steady start of its own
        lam=timed(st,.1,laminar=True); a=st.split('\n'); i=a.index('[turbulence]'); j=next(q for q in range(i+1,len(a)) if a[q].startswith('[')); del a[i:j]; a=[q for q in a if not q.startswith('turbulence_')]
        run('A4_start',"\n".join(a),cells,'--max-iterations',ITS,'--checkpoint','A4_start.rcfd'); run('A4_L',lam,cells,'--restart-from','A4_start.rcfd',*back[2:])
