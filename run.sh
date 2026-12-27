set -u
mkdir -p out
cargo test -q --release --no-run -p rcfd-api --test probe_f1490 || exit 1
export BIN=$(ls -t target/release/deps/probe_f1490-* | grep -v '\.d$' | head -1) RAYON_NUM_THREADS=1
bad="ring-pimple-mesh2 ring-pimple-mesh4 ring-piso-mesh2 ring-piso-mesh4 ring-piso-both4 sector-pimple-mesh4 sector-piso-mesh2 sector-piso-mesh4"
good="ring-pimple-both2 ring-pimple-both4 ring-piso-both2 sector-pimple-mesh2 sector-pimple-both2 sector-pimple-both4 sector-piso-both2 sector-piso-both4"
bases="ring-pimple-mesh1 ring-piso-mesh1 sector-pimple-mesh1 sector-piso-mesh1"
{
for r in $bad; do for c in key key+wF key+kF key+wF+kF key+wC key+kC key+wE key+kE key+wE+kE key+wB+kB key+N4 key+eul key+wF+kF+N4 key+wF+N4; do echo $r+$c; done; done
for r in $good $bases; do for c in key key+wF key+kF key+wF+kF key+wF+kF+N4 key+wF+N4; do echo $r+$c; done; done
for r in $bases; do echo $r+wF; echo $r+wF+kF; done
} > list
xargs -P 4 -I{} bash -c 'F1490_CASE={} timeout 600 $BIN --nocapture > out/{}.txt 2>&1 || echo "NOT PASSED {}" >> out/{}.txt' < list
echo "=== summary: verdict, largest omega / Q with step, lowest raw omega and k, first step with a raw value below 0 (w, k), solves with one (w, k), cells acted on (w, k) of all cell solves"
for i in $(cat list); do
  awk -v id=$i '/^S /{q=m=l="";for(j=1;j<=NF;j++){if($j=="Q")q=$(j+1);if($j=="max")m=$(j+1);if($j=="step")s=$(j+1)}
      if(m/q>M){M=m/q;ST=s}; if(m/q>2&&!F2)F2=s; T++}
    /^L /{e=$2;s=$4;if(LO[e]==""||$10+0<LO[e]+0)LO[e]=$10; if($8>0){N[e]++; if(!F[e])F[e]=s}; A[e]+=$6}
    /^R .* cells /{C=$4}
    END{if(T==0){print "T " id " NO SWEEP";exit} v=(M>1000)?"RUNS_AWAY":(M<=2)?"cured":"reduced"; printf "T %-36s %-9s %.3e step %d first>2Q %d | low w %s k %s | first<0 w %d k %d | solves<0 w %d k %d of %d | acts w %d k %d of %d\n",id,v,M,ST,F2,LO["w"],LO["k"],F["w"],F["k"],N["w"],N["k"],T,A["w"],A["k"],T*C}' out/$i.txt
done
grep -h "watch\|failed\|NOT PASSED\|REFUSED\|panicked" out/*.txt
echo "=== first solves with a value below zero"
for i in $(cat list); do for e in w k; do awk -v id=$i -v e=$e '$1=="L"&&$2==e&&$8>0{print id, $0; if(++n==2)exit}' out/$i.txt; done; done
echo "=== balances of the runs that are not cured with a control"
for i in $(cat list); do case $i in *key+[wk]F*) grep -q "^P HIGH\|^P NOTPOS" out/$i.txt && { echo "--- $i"; grep "^P " out/$i.txt | head -40; } ;; esac; done
exit 0
