E=$(ls target/release/deps/vd_sst_valve_f1585-* | grep -v '\.d$' | head -1)
mkdir -p v2
export V_SAY=1
go(){ n=$1; shift; echo "env $* timeout 5400 $E --nocapture v2_trial > v2/$n.txt 2>&1"; }
{ go move_base V_IN=1e-8
  go move_up V_UP=1
  go move_up_in V_UP=1 V_IN=1e-10 V_MAX=400
  go still_up V_UP=1 V_STILL=1
} > v2.txt
xargs -P 4 -I{} bash -c '{}' < v2.txt
for f in v2/*.txt; do echo "== $f"; grep -aE "V2STEP|V2TRIAL|panick" $f; done
