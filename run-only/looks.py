# F-1813 (ADR 1869) G-6: what the estimates of stability cost a run in time. usage: looks.py <repaired> <today>
import sys,os,subprocess,time,json
import full
src=open('first.py').read(); exec(src[src.index('def timed'):src.index('LOOSE=')]); hs=full.heights(2e-4,1.25,.12)
new,old=map(os.path.abspath,sys.argv[1:3])
def say(*a): print('RESULT',*a,flush=True)
def go(exe,name,text,*more):
    open(name+'.toml','w').write(text); t=time.time()
    r=subprocess.run([exe,'run',name+'.toml','--out',name,'--threads','4','--quiet',*map(str,more)],capture_output=True,text=True); s=time.time()-t; log=r.stdout+r.stderr; open(name+'.log','w').write(log)
    try: p=json.load(open(name+'/monitors.json'))['series']['p']['y']
    except Exception: p=[float('nan')]
    return r.returncode,s,len(p),p[-1],log
for m,n,h in(('L',4,hs),('N',21,[])):
    cells=full.make(n,1.,'hex','duct.msh',h)[0][5]; st=full.CASE.format(key='',turb=''); rc,s,_,_,_=go(new,'A0_'+m,st,'--max-iterations',300,'--checkpoint','A0_%s.rcfd'%m); say(m,cells,'cells, steady exit',rc,'%.0f s'%s); T={}
    for who,exe in(('repaired',new),('today',old)):
        for k in(1,200):
            for c,key in(('on',''),('off','pressure_lag_check = "off"')):
                name='%s_%s_%d_%s'%(m,who,k,c); rc,s,q,p,log=go(exe,name,timed(st,.1,key),'--restart-from','A0_%s.rcfd'%m,'--max-steps',k); T[who,k,c]=s
                say(name,'exit',rc,'%.1f s'%s,'steps',q,'last pressure %.12g'%p,log[-300:].replace('\n',' / ') if c=='on' and k==200 else '')
        say(m,who,'| first step: with the estimate %.1f s, without %.1f | 200 steps: %.1f and %.1f s, so the estimates take %.1f s = %.0f %% of the run'%(T[who,1,'on'],T[who,1,'off'],T[who,200,'on'],T[who,200,'off'],T[who,200,'on']-T[who,200,'off'],100*(1-T[who,200,'off']/T[who,200,'on'])))
    say(m,'a run of 200 steps as a user starts it: %.1f s today, %.1f s repaired, %.2f times faster'%(T['today',200,'on'],T['repaired',200,'on'],T['today',200,'on']/T['repaired',200,'on']))
