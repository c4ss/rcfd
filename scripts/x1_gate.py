import json,sys
def rows(f):
    r={}
    for l in open(f,encoding='utf8'):
        e=json.loads(l)
        if e.get('event')=='iteration': r[e['index']]=e
    return r
a,b=rows(sys.argv[1]),rows(sys.argv[2])
print(min(a),max(a),min(b),max(b))
both=sorted(set(a)&set(b)); bad=0
for i in both:
    x={k:v for k,v in a[i].items() if k not in('seq','wall_s','elapsed_s','done')}; y={k:v for k,v in b[i].items() if k not in('seq','wall_s','elapsed_s','done')}
    d=[k for k in x if x[k]!=y.get(k)]; bad+=bool(d); print(i,'equal' if not d else d)
print('X1',len(both),'steps,',bad,'differ')
