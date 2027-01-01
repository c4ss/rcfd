# older tests of F-1810 on its final code, one part of them
set +e; bad=0
t() { cargo test --release --locked -p $1 --test $2 > t.log 2>&1 && echo "RESULT $2 ok $(grep -ao '[0-9]* passed' t.log)" || { bad=1; echo "RESULT $2 FAILED"; grep -aE "panicked|FAILED|^error" -A4 t.log | cut -c1-400 | head -40; }; rm -f target/release/deps/$2-*; }
of() { grep -lE "CondensedLdlt|SupernodalLdlt|PackedLdlt|ContactOptions|contact_solver|estimate" crates/$1/tests/*.rs | grep -v old_bits | sed 's#.*/##; s#\.rs$##'; }
MEM="solid_case_condensed_f1643 solid_case_one_condensation_f1672 solid_case_cheaper_f1669 solid_case_friction_f1615 solid_case_states_contact_f1656 solid_case_together_f1660 solid_case_continued_f1661 solid_case_neighbouring_load_f1670 solid_case_section_on_flat_face_f1692 solid_case_yielding_f1738 solid_case_factor_file_f1810"
case $1 in
  memory)
    b() { cargo test --release --locked -p rcfd-linalg --test old_bits -- --nocapture --test-threads=1 > raw.log 2>&1; r=$?; tr -d '\r' < raw.log | grep -ao "BITS .*" > $1.txt; [ $r = 0 ] && [ $(wc -l < $1.txt) = 78 ] || { bad=1; echo "RESULT old_bits $1 FAILED to run, $(wc -l < $1.txt) lines"; tail -30 raw.log; }; }
    b new; git checkout -q 2be337880 -- crates/rcfd-linalg/src || exit 1; b old; git checkout -q HEAD -- crates/rcfd-linalg/src; touch crates/rcfd-linalg/src/*.rs
    cmp old.txt new.txt && echo "RESULT the bits of $(wc -l < new.txt) solves in memory are those of before ok" || { bad=1; diff old.txt new.txt | head -40; echo "RESULT bits of before FAILED"; }
    t rcfd-linalg condensed_f1643; t rcfd-linalg low_rank_f1669; t rcfd-linalg factor_file_f1810
    for f in $MEM; do t rcfd-api $f; done ;;
  rest)
    for f in $(of rcfd-linalg); do t rcfd-linalg $f; done; for f in $(of rcfd-cli); do t rcfd-cli $f; done
    cargo build --release --locked -p rcfd-runner -p rcfd-cli -p rcfd-mcp -p rcfd-workspace --bins || exit 1
    for f in $(of rcfd-mcp); do t rcfd-mcp $f; done; t rcfd-workspace solid_continue_f1661 ;;
  *) for f in $(of $1 | awk "NR % $2 == $3"); do case " $MEM " in *" $f "*) ;; *) t $1 $f ;; esac; done ;;
esac
exit $bad
