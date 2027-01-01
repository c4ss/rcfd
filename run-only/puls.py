# F-1794 (ADR 1850) R9: a channel with wall functions and a pulsating inflow. usage: puls.py <exe> [key]
import sys,json,subprocess,os,time
exe=os.path.abspath(sys.argv[1]); KEYS=(('scaled',''),('exact','wall_omega_rows = "exact"\n')) if len(sys.argv)<3 else (('scaled',''),)
PER=2.0
def case(n,tol,cap,key,rest=''):
    return f'''[mesh]
generator = "box_2d"
nx = 40
ny = 20
lx = 8.0
ly = 1.0
[physics]
nu = 1e-5
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "1 [m/s] * (1 + 0.5*sin(2*pi*t/{PER} [s]))"
turbulence_spec = "intensity_length"
turbulence_intensity = 0.05
turbulence_length = 0.07
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
[solver]
algorithm = "pimple"
time_scheme = "bdf2"
convection = "linear_upwind"
alpha_u = 1.0
n_outer = {cap}
outer_tolerance = {tol}
dt = {PER/n!r}
end_time = {6*PER}
[turbulence]
model = "k_omega_sst"
{key}{rest}[reports.p]
type = "area_average"
field = "p"
patch = "xmin"
[reports.nut]
type = "volume_average"
field = "nut"
[reports.omega]
type = "volume_average"
field = "omega"
[reports.w]
type = "probe"
field = "omega"
point = [6.0, 0.125, 0.5]
[reports.tau]
type = "force"
patch = "ymin"
'''
def run(name,text):
    open(name+'.toml','w').write(text); t=time.time(); r=subprocess.run([exe,'run',name+'.toml','--out',name,'--threads',os.environ.get('T','4'),'--quiet'],capture_output=True,text=True,env={**os.environ,'R94LOG':'1'}); log=r.stdout+r.stderr; open(name+'.log','w').write(log)
    if r.returncode not in(0,5): print('RESULT R9',name,'exit',r.returncode,log[-500:],flush=True); return None
    s=json.load(open(name+'/monitors.json'))['series']; L=[l.split()[1:] for l in log.splitlines() if l.startswith('R94 ')]; n=len(s['p']['y'])
    return s,len(L)/n if L else float('nan'),L,time.time()-t,next((l for l in log.splitlines() if 'outer' in l),'')
last=lambda s,k,n:[float(v) for v in s[k]['y'][-n:]]
def off(a,b): m=max(b)-min(b) or 1; return 100*max(abs(x-y) for x,y in zip(a,b))/m
Q=('p','nut','omega','w','tau')
for n in(40,):
    ref=run('ref',case(n,1e-6,50,KEYS[-1][1]))
    if not ref: sys.exit(1)
    print('RESULT R9 reference: outer passes a step %.1f'%ref[1],ref[4][:200],'swing in the last period',{q:'%.3g to %.3g'%(min(last(ref[0],q,n)),max(last(ref[0],q,n))) for q in Q},flush=True)
    for w,k in KEYS:
        for lab,tol,cap in(('1 pass',0,1),('2 passes',0,2),('5 passes',0,5),('tolerance 1e-3',1e-3,50),('tolerance 1e-5',1e-5,50)):
            r=run('p_%s_%s'%(w,lab.replace(' ','_')),case(n,tol,cap,k))
            if r:
                h=r[2][-n:]; print('RESULT R9',w,lab,'passes a step %.2f'%r[1],'%.0f s'%r[3],'largest distance in the last period, percent of the swing:',{q:'%.3f'%off(last(r[0],q,n),last(ref[0],q,n)) for q in Q},'held %s, free rows left, median %.1e'%(h[-1][0],sorted(float(x[4])/max(float(x[2]),1e-300) for x in h)[len(h)//2]) if h else '',r[4][:160],flush=True)
a,b=(json.load(open('p_%s_tolerance_1e-5/monitors.json'%w))['series'] for w in('scaled','exact')); d={q:off(last(a,q,40),last(b,q,40)) for q in('p','nut','omega','tau')}
print('RESULT R9 scaled against exact, settled:',{q:'%.4f'%v for q,v in d.items()},'held' if max(d.values())<=.1 else 'MISSED',flush=True)
