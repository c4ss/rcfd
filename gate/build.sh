# Builds the arms of the timing of ADRs 1679, 1685 and 1686 into $1: base, tip, trial (F-1601), off and once (F-1600).
set -euo pipefail
out=$(realpath -m "$1"); mkdir -p "$out"; root=$PWD; src=$RUNNER_TEMP/src; export CARGO_TERM_COLOR=never
bench=crates/rcfd-api/examples/moving_compressible_bench.rs
build() { # <arm> <commit> <example>... ; one tree, one target directory, one path for every arm
  local arm=$1 commit=$2; shift 2
  [ -d "$src" ] || git worktree add -q --detach "$src" "$commit"
  git -C "$src" checkout -q --force --detach "$commit"; git -C "$src" clean -fdq -e target
  # the same bench in every arm, with the size of ADR 1686 beside those of ADR 1679
  sed 's/\[(&str, usize, usize); 2\] = \[("small", 9, 60), /[(\&str, usize, usize); 3] = [("small", 9, 60), ("medium", 14, 20), /' "$root/$bench" > "$src/$bench"
  grep -q '"medium", 14, 20' "$src/$bench"
  [ "$arm" != trial ] || git -C "$src" apply "$root/gate/trial-f1601.patch"
  for example in "$@"; do (cd "$src" && cargo build --release -p rcfd-api --example "$example"); done
}
TIP=959741505 BASE=56ed41d39 ONE=116f4deb6b81d6200f9adebac4437e9f8d554213
build base $BASE moving_compressible_bench; cp "$src/target/release/examples/moving_compressible_bench" "$out/base"
build tip $TIP moving_compressible_bench; cp "$src/target/release/examples/moving_compressible_bench" "$out/tip"
build trial $TIP moving_compressible_bench; cp "$src/target/release/examples/moving_compressible_bench" "$out/trial"
build one "$ONE" moving_compressible_bench one_solve_bench
cp "$src/target/release/examples/moving_compressible_bench" "$out/off"; cp "$src/target/release/examples/one_solve_bench" "$out/once"
sha256sum "$out"/*
