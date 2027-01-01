# usage: top.sh NAME TEST VAR=..: the largest change of the closure in the last passes of a step that used them all
n=$1; t=$2; shift 2
env "$@" WATCH=1 timeout 3000 $E --nocapture $t 2>&1 | awk '/^TOP/{t=$0} /^FLOW pass (39[3-9]|400)/{print substr(t,1,330); print substr($0,1,110)} / step/{print}' | head -90 > out/top_$n.txt
