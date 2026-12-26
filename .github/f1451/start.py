"""Start folders of ADR 1590 from the stored runs. Usage: start.py wall|plate|fixed OLD START OUT"""
import json,shutil,sys,os
kind,old,start,out=sys.argv[1:]
os.makedirs(start,exist_ok=True); os.makedirs(out,exist_ok=True)
rd=lambda p: json.load(open(p))
cp=lambda a,b: shutil.copy(os.path.join(old,a),b)
last=rd(f'{old}/chain/last.json')
at=lambda x,y,v: (y[0] if v<=x[0] else y[-1] if v>=x[-1] else next(y[i]+(y[i+1]-y[i])*(v-x[i])/(x[i+1]-x[i]) for i in range(len(x)-1) if v<=x[i+1]))
if kind=='wall':
    held=last['held']
    for k in range(6):
        p=rd(f'{old}/rest/room-rest.json' if k==0 else f'{old}/wall-chain/room-w{k}.json')['plane']['p']
        held=[a+(b-a)/3 for a,b in zip(held,p)]
    q=rd(f'{old}/wall-chain/exit-w6.json')['plane']
    print('held against the plane of exit-w6: largest difference',max(abs(at(last['r'],held,r)-p) for r,p in zip(q['r'],q['p'])))
    last['held']=held
    for e in ('json','rcfd'):
        cp(f'wall-chain/exit-w6.{e}',f'{start}/exit-6.{e}'); cp(f'wall-chain/room-w6.{e}',f'{start}/room-rest.{e}')
else:
    for e in ('json','rcfd'):
        cp(f'simple/key-again.{e}',f'{start}/exit-6.{e}')
        if kind=='plate': cp(f'chain/room-7.{e}',f'{start}/room-rest.{e}')
json.dump(last,open(f'{start}/last.json','w'))
