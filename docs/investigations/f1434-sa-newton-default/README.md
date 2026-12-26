# F-1434: `newton` or `lagged` as the default linearisation of the SA destruction term

The registration, the limits, the results and the recommendation are in
[ADR 1558](../../adr/1558-f1434-registration-sa-newton-as-the-default-linearisation.md).

`results.json` has one entry for each run, `<pair>.<form>`: iterations, exit code (0: residual targets met, 5: the cap of
8000, 6: the divergence guard), the reason that the solver gives, the last value of every report, and the range of cl_eff
and cd_eff over the last 1000 iterations. The case files are made from the committed ones:

    python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>
    python scripts/f1434_sa_newton_study.py run <rcfd> <work> SA RN K B F S
    python scripts/f1434_sa_newton_study.py collect <work> results.json
    python scripts/f1434_sa_newton_study.py table results.json

`crates/rcfd-api/tests/sa_newton_study_f1434.rs` judges the record without a solver.
