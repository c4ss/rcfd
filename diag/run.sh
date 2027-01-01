export E=$(ls target/release/deps/diag_f1585-* | grep -v '\.d$' | head -1)
export TIE=1 BOUND=1 PHI=1
mkdir -p out
go(){ n=$1; t=$2; shift 2; u=""; case "$*" in *BOUND=0*) u="-u BOUND"; set -- "${@/BOUND=0/}";; esac; echo "env $u $* timeout 5000 $E --nocapture $t > out/$n.txt 2>&1"; }
{ for m in 80,40 72,42 60,38 48,41 60,39 76,40 160,80; do go only_$m t1_ RHOUP=1 ONLY=$m; done
  go same t1_ RHOUP=1 ONLY=80,40 SAME=1
  go same_c t1_ RHOUP=1 ONLY=48,41 SAME=1
  echo "bash diag/top.sh t1_up t1_ RHOUP=1 ONLY=80,40"
  echo "bash diag/top.sh t1_bj t1_ BJ=1 ONLY=80,40"
  echo "bash diag/top.sh a1 g_bench COMP=1 FIRST=6e-3 STEPS=4"
  echo "bash diag/top.sh a04 g_bench COMP=1 FIRST=6e-3 STEPS=4 RMT=0.4"
  echo "bash diag/top.sh np g_bench COMP=1 FIRST=6e-3 STEPS=4 NOPROD=1"
  go c_np g_bench COMP=1 FIRST=6e-3 STEPS=6 NOPROD=1
  go c_fix g_bench COMP=1 FIRST=6e-3 STEPS=6 FIX=1e9
  go c_keep g_bench COMP=1 FIRST=6e-3 STEPS=6 KEEP=1
  go c_au g_bench COMP=1 FIRST=6e-3 STEPS=6 AU=0.5
} > jobs.txt
xargs -P 4 -I{} bash -c '{}' < jobs.txt
for f in out/only* out/same*; do grep -h "T1 ONLY\|panick" $f || echo "$f nothing"; grep -c "  step:" $f; done
for f in out/top_*; do echo "== $f"; head -40 $f; done
for f in out/c_*; do echo "== $f"; grep -aE "resting step|^G  |panick" $f | cut -c1-200; done
