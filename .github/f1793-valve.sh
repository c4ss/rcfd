# One run of the valve of F-1793 (ADR 1849, amendment 2), by name; $E is the built test.
export RAYON_NUM_THREADS=1 PASS_LOG=1
case $1 in *_300) export TRIAL_PASSES=300 ;; esac
case $1 in *half) export TRIAL_DT=5e-5 ;; esac
case $1 in *alpha_1*) export TRIAL_ALPHA=1.0 ;; alpha_0.7) export TRIAL_ALPHA=0.7 ;; esac
case $1 in upwind*) export TRIAL_SCHEME=upwind ;; van_albada) export TRIAL_SCHEME=van_albada TRIAL_FLUID='density_scheme = "upwind"' ;; smooth) export TRIAL_SMOOTH=1 ;; esac
case $1 in *_rho) export TRIAL_FLUID='density_scheme = "upwind"' ;; flux) export TRIAL_FLUID='pressure_upwind = "flux"' ;; esac
# everything that may help at once
case $1 in all*) export TRIAL_SCHEME=upwind TRIAL_ALPHA=1.0 TRIAL_FLUID='density_scheme = "upwind"
pressure_upwind = "flux"' ;; esac
timeout 20000 "$E" --ignored --nocapture f1793_valve > "$1.txt" 2>&1
echo "ended with $?" >> "$1.txt"
