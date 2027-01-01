E=$(ls target/release/deps/vd_sst_valve_f1585-* | grep -v '\.d$' | head -1)
mkdir -p v2
export V_SAY=1
go(){ n=$1; shift; echo "env $* timeout 5400 $E --nocapture v2_trial > v2/$n.txt 2>&1"; }
{ go move_base V_IN=1e-8
  go still_base V_STILL=1
  go move_p V_P=1e-10
  go still_p V_STILL=1 V_P=1e-10
  go move_in V_IN=1e-10 V_MAX=400
  go still_in V_STILL=1 V_IN=1e-10 V_MAX=400
  go move_both V_IN=1e-10 V_P=1e-10 V_MAX=400
  go still_both V_STILL=1 V_IN=1e-10 V_P=1e-10 V_MAX=400
  go move_up V_UP=1
  go move_up_both V_UP=1 V_IN=1e-10 V_P=1e-10 V_MAX=400
} > v2.txt
xargs -P 4 -I{} bash -c '{}' < v2.txt
for f in v2/*.txt; do echo "== $f"; grep -aE "V2STEP" $f | awk 'NR%10==0 || NR<4'; grep -aE "V2TRIAL|panick|V2 mass" $f; done
