# Second real-data run of the registered tests (Vahalová 2021)

Record of the second run of the merged driver (`run`) on the dataset doi:10.5281/zenodo.4382342 (version 10.5281/zenodo.4382343), as registered in `docs/model-spec.md` as amended through Amendment 6. The simulator and the model it fits are a hypothesis, not evidence. This record is local; it has not been pushed or published.

Files in this directory:

- `run.stdout`, `run.stderr`, `run.exit`, `run.walltime`: the one run, verbatim (exit status 0, wall time 21.793 s, standard error empty).
- `check.stdout`, `check.stderr`, `check.exit`: the structural check of step 2 (exit status 0, standard error empty).
- `commands.txt`: the commands exactly as run.
- Byte-identity check (step 4), made by the reviewer and reported in the room: `taskset -c 0,1 target/release/ros-photon-sim run <dataset>`, from the worktree root, with the same binary (SHA-256 a86cf114419971e93d804f52e2263f78908153a6069b91356125f756bb4dba46); exit status 0, standard error empty, standard output 24592 bytes and identical to `run.stdout` (cmp); SHA-256 of both 5a8c6b1fcde9f8430ed015eb0b320cbe532f6fd02ef7a30b8e9c955baef87cab. Its output was kept outside the worktree. No other run was made.
- `build-and-machine.txt`, `build.log`: the build and machine record.

Parts A to F are kept apart. Every number in parts A, B, D and F is copied from `run.stdout`, `check.stdout` or the build record; part B is `run.stdout` itself, with its headings moved down one level and nothing else changed.

## A. Provenance

- Build commit: dc04f51a20ed9fffd57748ec3640d1221e2eec6a (main, the merge of PR #16), with no -dirty mark. `git status --short` was empty and HEAD was this commit before anything was written. CI on main at this commit (workflow "ci", run 47244241556) concluded success.
- Binary: `target/release/ros-photon-sim`, SHA-256 a86cf114419971e93d804f52e2263f78908153a6069b91356125f756bb4dba46, built by `cargo build --release` (exit status 0, no warnings). rustc 1.98.0 (88d9e12ae 2026-08-18); cargo 1.98.0 (797e8a9bc 2026-08-05). CPU: 13th Gen Intel(R) Core(TM) i7-13700KF, 24 logical CPUs (nproc).
- Specification: `docs/model-spec.md` as amended through Amendment 6 (A6.1–A6.16), as the provenance record of the run states.
- Structural check (step 2): the table printed by `check` is identical, row for row, to the table in the body of PR #4 (and so to the table of Section A of the specification).
- Input files: the driver read 22 files and reports each SHA-256 as "matches" against `data/README.md`. No file reports a mismatch. `Fig4/4b/a_bioreactor_yeast-wt-YPD.csv`, which `data/README.md` lists as byte-identical to Fig4/4a run c and "not an independent control", is read by `check` and not listed by `run`.
- Control breaches (A2.15): "0 voided fits, 0 checked points with no q, largest q 0.0000. Every fit searched with exact bin values (Eq. 10)."
- Seeds: "none (the driver draws no random numbers)".
- Date of the run: 2026-12-03 (local time, EST; 2026-12-04 UTC).
- Approval: the repository owner approved this run on 2026-12-02 with the instruction "amend, fix, re-run; results are kept local first".

The provenance section of `run.stdout`, verbatim:

### Provenance

- Build: git commit dc04f51a20ed9fffd57748ec3640d1221e2eec6a
- Specification: docs/model-spec.md as amended through Amendment 6 (A6.1–A6.16)
- Seeds: none (the driver draws no random numbers)
- Control breaches (A2.15): 0 voided fits, 0 checked points with no q, largest q 0.0000. Every fit searched with exact bin values (Eq. 10).

| File read | SHA-256 | Against data/README.md |
|---|---|---|
| Fig4/4a/a_bioreactor_yeast-wt-YPD_BAL.csv | 86106d82b90866424949a01a89770fc17302b9390bf848014f48ac06a688ce8e | matches |
| Fig4/4a/b_bioreactor_yeast-wt-YPD_BAL.csv | 033cd61a7f78e121ca3e57b9382cf6116f8e4704ebe950a9f8d78d23599e08e5 | matches |
| Fig4/4a/c_bioreactor_yeast-wt-YPD_BAL.csv | 05c963459411d49a38ba32b14f9d157a385245ee7aade83560d0cc367c7b8fdd | matches |
| Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv | 86cf21b55e4e162905a25d66e9c4516ff23043ea74ea90ad4605fd9432b2bf57 | matches |
| Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv | 6c69f18ec6e81ad233151a62eb094cef311f98f7eae551a7fb5e8bf8e6883723 | matches |
| Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv | b3c4b220ba73c6e5a03727c02e89415395762fcd72c6507378cb1e61508f808c | matches |
| Fig4/4b/b_bioreactor_yeast-wt-YPD_0p1mM-asorbic-acid.csv | 600bb99ac0109976c8de522cb4ec187019b7a2090f44456ccf1b0b06d36378d5 | matches |
| Fig4/4b/c_bioreactor_yeast-wt-YPD_1mM-ascorbic-acid.csv | 35dd1eb877e0935a5e88b6dc40f76ffef78eb25c8869cb6050d39076ddca9258 | matches |
| Supplementary/S2_BAL-YPD.csv | e306e86a4d55bee6a47a749aba02d3e669b81c2db3bdf21b4280bfdaf192dc3b | matches |
| Supplementary/S3_BAL,growth_glucose-injection.xls | 5ca11bd84f2e1f4502d1acdfbaa12855b8bdb35f472db60bb5232a334ef6c20a | matches |
| Fig3/Fig3ab_kinetics/a_h2o_0yeast_FeSO4_addH2O2_1.csv | 5309d53bc634e04b5e82bcff9b255355902f3f4cf5fb1877bef10c0f20cb7414 | matches |
| Fig3/Fig3ab_kinetics/b_h2o_0yeast_FeSO4_addH2O2_2.csv | f87d8ecb1b1e03496f8fdd50c54aa53c6c367f4788fae8fe97c01d965cee50fa | matches |
| Fig3/Fig3ab_kinetics/c_h2o_0yeast_FeSO4_addH2O2_3.csv | afccc8581b3792d87b2d8c735dbf268fed3de3d591170fd46fbafadbef559201 | matches |
| Fig3/Fig3ab_kinetics/d_h2o_yeast_1E7_FeSO4_addH2O2_1.csv | 18b406aca6400ebaa7072fde32911b3f656d89fa40c2f0d27d2648305341809b | matches |
| Fig3/Fig3ab_kinetics/e_h2o_yeast_1E7_FeSO4_addH2O2_2.csv | 1f26b489a8a0ad2c77bff8077323ed60cd4f0bcd6097e3eeb4a76b3e66f9f820 | matches |
| Fig3/Fig3ab_kinetics/f_h2o_yeast_1E7_FeSO4_addH2O2_3.csv | 58532c4dedd2ff99dccc2c10ac0e79d378d89dfe85fddc16176f67b017c7cb29 | matches |
| Fig3/Fig3ab_kinetics/g_h2o_yeast_1E8_FeSO4_addH2O2_1.csv | 85d7c7711e17b70f40675fc1d2e8cbfe52d2e0db0e0796a05c55c71255be47bd | matches |
| Fig3/Fig3ab_kinetics/h_h2o_yeast_1E8_FeSO4_addH2O2_2.csv | dfdc651b21984d4ed29ecd2a7854d8a8dd75c198176c0039aca47840275fe0ae | matches |
| Fig3/Fig3ab_kinetics/i_h2o_yeast_1E8_FeSO4_addH2O2_3.csv | ddcab9a512866c3b7635d84d93f7a97a2fdbe16cead43f86058ddb8b1909c707 | matches |
| Fig3/Fig3ab_kinetics/j_h2o_yeast_1E9_FeSO4_addH2O2_1.csv | 4d45eab7f20aadc1938c389aad00a752840fea60b320cd873ff406d40e8f101b | matches |
| Fig3/Fig3ab_kinetics/k_h2o_yeast_1E9_FeSO4_addH2O2_2.csv | 8fc111232d4871d1e072545fb4026ad83b551c163d08e1e6bd1c6494cbaaeadb | matches |
| Fig3/Fig3ab_kinetics/l_h2o_yeast_1E9_FeSO4_addH2O2_3.csv | d05fda8c5456a17fe83caabf376dc1403a1eff9e7b7ad101e8081f12d513fa31 | matches |

## B. Registered outcomes

As the driver wrote them. The registered thresholds are the "Pass" and "Fail" columns of each test table, which reproduce Section 6.2. The rule for a rung (Section 4.3): "A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs." The band of F takes its row from the levels 0.005, 0.01, 0.02 and 0.05, with SD 9.3, 21, 24 and 29 cps (A5.8). The primary ladder is the one calibrated on run a; the ladders calibrated on runs b and c are secondary, "reported but not decisive" (Section 4.3).

### S2 calibration (Section 4.3)

F = 76.87937116815307, A = 76.48772084640001, T_e = 9.637668169384948 h, t0 = 0 (on bound) h; chi2 = 0.2077 on 16 bins of 1 h; fractional RMS of the residuals = 0.0057; s for every cell-run fit = 0.0500; search (A5.2): fixed start 1 reported, ends (chi2, P) (0.20774935763514607, 1.6367e-11), (0.20774935765101504, 3.3933e-11), (0.20774935769415265, 7.1299e-11), converged (A5.3); band of F (A5.8): row 0.01

### Test outcomes

| Test | Statistic | Pass | Fail | Verdict | Not computable |
|---|---|---|---|---|---|
| T1 | chi2/dof (i) = 1.341919771394134; chi2/dof (ii) = 0.09937923074528922; (30 bins with data; (i) F = 92.5939, A = 73.3053, tau = 2.3751 h; (ii) F = 80.12298901867179, A = 78.64572266474013, T_e = 5.467977872496151 h, t0 = 0.000000000012119101252644867 h) | chi2/dof > 2 for (i) and <= 2 for (ii) | chi2/dof <= 2 for (i), or > 2 for (ii) | fail |  |
| T2 | R_c/R_S2 = 1.1838698770911116; R_S2 = 2.2719084255957975; R_c = 2.689643948572358; R_a (reported only) = -6.1938232161874485; R_b (reported only) = -33.21832884097001 | 0.67 <= R_c/R_S2 <= 1.5 | R_c/R_S2 < 0.5 or > 2 | pass |  |
| T3 | D_b = 0.8722194900728809; Omega_b = 0.10460247044084947; D_c = 0.8447479755057427; Omega_c = 0.06621057698576471 | D_r > 0.5 and Omega_r < 0.1 in both runs | D_r <= 2 Omega_r + 0.1 in either run | inconclusive |  |
| T4 | abs(t_pH − t_d), b = 0.20833350000000017; abs(t_pH − t_d), c = 0.12499983333333375; (t_pH,b = 13.0416665 h; t_pH,c = 13.2083335 h) | abs(t_pH − t_d) <= 0.25 h in both | > 0.5 h in either | pass |  |
| T5 | Lambda_a = 0.11986564468426181; Lambda_b = 0.1549662839564835; Lambda_c = 0.5237169313808757; (t_d,a = 12.916666666666666 h; λ_a = 0.050859895573784224 h⁻¹; Â_a = 119.5441 cps; t_d,b = 13.25 h; λ_b = 0.06409918850245819 h⁻¹; Â_b = 178.6762 cps; t_d,c = 13.333333333333334 h; λ_c = 0.21527275492044404 h⁻¹; Â_c = 819.2114 cps) | Lambda_r >= 0.85 in all three | Lambda_r < 0.85 in two or more | fail |  |
| T6 | q = 0.5951255245290157; Σ(0) = 33762.333333333336; Σ(10⁷) = 55500; Σ(10⁸) = 119335.66666666667 | 0.7 <= q <= 1.3 | q < 0.5 or q > 1.5 | inconclusive |  |
| T7 | median p = 0.8205896113985409; p_a = 0.9805343096228354; p_b = 0.7892331139213431; p_c = 0.8205896113985409; p_d = 1.7536128023426465; p_e = 1.40073846045394; p_f = 0.9197607814684583; p_g = 0.6099096253574761; p_h = 0.726095595112221; p_i = 0.5806738795557957; p_j = 1.0594188097089523; p_k = 0.565684714277316; p_l = 0.7052825525701716; exponential chi2/dof_a = 43.09865441491041; exponential chi2/dof_b = 116.87205110996456; exponential chi2/dof_c = 82.73750257980477; exponential chi2/dof_d = 30.864969748312866; exponential chi2/dof_e = 23.670658606358; exponential chi2/dof_f = 25.30451271271882; exponential chi2/dof_g = 115.86769531754771; exponential chi2/dof_h = 137.8459885310445; exponential chi2/dof_i = 51.91586280682391; exponential chi2/dof_j = 37.39774427172762; exponential chi2/dof_k = 113.89569344286963; exponential chi2/dof_l = 106.87926105913873; (a: A = 2671.3998, t_s = 3.2543 s, power-law chi2/dof = 4.5322, exponential A = 1263.4006, tau = 34.9060 s; b: A = 18144.0169, t_s = 0.1599 s, power-law chi2/dof = 2.1122, exponential A = 1684.2168, tau = 53.0346 s; c: A = 9154.1630, t_s = 0.4930 s, power-law chi2/dof = 0.9229, exponential A = 1814.5786, tau = 37.2079 s; d: A = 5950.7533, t_s = 7.1259 s, power-law chi2/dof = 23.1170, exponential A = 3962.8551, tau = 11.9177 s; e: A = 3590.6040, t_s = 8.5219 s, power-law chi2/dof = 6.8140, exponential A = 2330.2415, tau = 23.8900 s; f: A = 6792.1897, t_s = 1.7878 s, power-law chi2/dof = 2.2730, exponential A = 2925.9566, tau = 21.2234 s; g: A = 1.1789e7, t_s = 7.9458e-6 s, power-law chi2/dof = 7.7497, exponential A = 4323.3227, tau = 91.9000 s; h: A = 9.0587e7, t_s = 4.6746e-6 s, power-law chi2/dof = 5.3424, exponential A = 5516.4899, tau = 73.4639 s; i: A = 14985.9674, t_s = 0.3909 s, power-law chi2/dof = 16.9892, exponential A = 3859.6320, tau = 65.4456 s; j: A = 30185.4208, t_s = 0.4549 s, power-law chi2/dof = 8.9032, exponential A = 5836.1271, tau = 9.1262 s; k: A = 1.5750e7, t_s = 6.4204e-7 s, power-law chi2/dof = 4.3530, exponential A = 2614.8750, tau = 97.3241 s; l: A = 8.4076e7, t_s = 1.2446e-6 s, power-law chi2/dof = 1.2509, exponential A = 2707.3881, tau = 54.6970 s) | p <= 1.3 in at least 10 of 12 files, and the exponential has chi2/dof > 2 in at least 10 | median p >= 1.7, or the exponential is acceptable (chi2/dof <= 2) in more than 2 files | pass |  |
| T8 | b: not computable | 0.6 <= b <= 1.4 | b < 0.4 | not computable | b: file d: ȳ(200-400 s) − B = -212.1328 is not positive |
| T9 (i) | fall of chi2_b + chi2_c = 2556.3094277567125; fall of chi2_b = 1668.9753726077927; fall of chi2_c = 887.3340551489198 | L1 earns its place | L1 does not | pass |  |
| T9 (ii) | ĉ_μ = 0.977082537669513 | ĉ_μ from the L1 fit on run a > 0.8 | ĉ_μ <= 0.8 | pass |  |
| T9 (iii) | fall of chi2_b + chi2_c = -5.214849426091689; fall of chi2_b = -13.745575334985613; fall of chi2_c = 8.530725908893913; (rung L2 on top of L1) | L2 (or L0+β if L1 fails) does not earn its place | it earns its place | pass |  |
| T9 (iv) | β̂ = -0.4576264673839577 | β̂ from run a, c_mu and β free, in [0, 2] | β̂ outside [0, 2] | fail |  |
| T10 | rho = 0.03870077518228709 | rho <= 0.10 | rho > 0.20 | pass |  |
| T11 | E/D = 0.016569641592870266; t_inj (h) = 12.112777777777778; t_d (h) = 13.666666666666666 | E/D <= 0.1 | E/D > 0.3 | pass |  |
| T12 | ratio, t_g = 16 h = 1.8860929019524915; ratio, t_g = 17 h = 2.2982347291749887 | ratio >= 1.5 for both t_g | ratio < 1.2 for both | pass |  |
| T13 | ȳ(last hour) (cps), a = 115.50555555555556; ȳ(last hour) (cps), b = 125.48055555555555; ȳ(last hour) (cps), c = 130.6575; ȳ(last hour) (cps), 0.1 mM = 111.67666666666666; ȳ(last hour) (cps), 1 mM = 94.40872464573492; (F = 76.87937116815307 cps) | ȳ(last hour) >= 0.9 F in every file | < 0.8 F in any file | pass |  |

### Rung scores

| Calibration run | Rung | Shape, fitted on the calibration run | chi2, calibration | chi2, held out | Sum held out | Earns its place | Fall of chi2 on the calibration run | A, G (cps), t_half (h): calibration; held out | Search (A4.8, A5.5) and listed ends (A5.7): calibration; held out |
|---|---|---|---|---|---|---|---|---|---|
| a, held out b and c | L0 | μ₀ = 0.4965 h⁻¹, κ = 0.1854 | 2797.4391 | 1696.4917; 990.9764 | 2687.4680 | – | – | 98.4439, 558.6636, 6.6396; 169.0602, 848.9385, 7.3312; 702.6256, 943.2418, 8.6137 | fixed start 1, 3 ends within 1e-6, P = 4.2472e-9, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 3.5009e-11, converged; fixed start 3, 3 ends within 1e-6, P = 4.7708e-12, converged |
| a, held out b and c | L1 | μ₀ = 0.2996 h⁻¹, κ = 0.0687, c_μ = 0.9771 | 31.9972 | 27.5163; 103.6423 | 131.1586 | yes | 2765.4418 | 18.6933, 1545.0255, 9.9968; 57.2064, 2030.5179, 10.3512; 504.0382, 1919.5976, 10.5894 | fixed start 2, 3 ends within 1e-6, P = 7.2804e-12, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 4.7587e-12, converged; fixed start 2, 2 ends within 1e-6, P = 3.5033e-11, converged |
| a, held out b and c | L2 | μ₀ = 0.3225 h⁻¹, κ = 0.0769, c_μ = 0.9864, β = -0.4576 | 26.9021 | 41.2619; 95.1116 | 136.3735 | no | 5.0951 | 51.1847, 1477.5007, 10.1771; 74.4753, 2266.0894, 10.5207; 543.3741, 1722.5312, 10.7351 | fixed start 2, 2 ends within 1e-6, P = 1.1625e-10, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 2.4266e-11, converged; fixed start 2, 2 ends within 1e-6, P = 1.1417e-11, converged |
| b, held out a and c | L0 | μ₀ = 0.3626 h⁻¹, κ = 0.0706 | 1686.9368 | 2803.6103; 998.5861 | 3802.1964 | – | – | 106.6594, 873.4710, 7.4610; 53.1384, 571.4967, 6.6592; 631.6455, 963.0773, 8.6579 | fixed start 1, 3 ends within 1e-6, P = 4.1144e-10, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 1.8954e-11, converged; fixed start 2, 3 ends within 1e-6, P = 5.1180e-11, converged |
| b, held out a and c | L1 | μ₀ = 0.3340 h⁻¹, κ = 0.1283, c_μ = 0.9859 | 8.5393 | 62.5154; 105.0706 | 167.5860 | yes | 1678.3974 | 87.0922, 2220.6268, 10.3661; 53.5210, 1681.4358, 10.0162; 521.4364, 2117.7630, 10.6255 | fixed start 1, 3 ends within 1e-6, P = 1.0063e-11, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 2.7624e-11, converged; fixed start 1, 3 ends within 1e-6, P = 5.2633e-12, converged |
| b, held out a and c | L2 | μ₀ = 0.3857 h⁻¹, κ = 0.1629, c_μ = 0.9928, β = -0.4308 | 6.9018 | 58.5752; 92.1653 | 150.7405 | yes | 1.6375 | 121.1748, 2638.5648, 10.5853; 95.2429, 1731.8377, 10.2547; 576.4809, 2025.4200, 10.8359 | nested start from L1, 4 ends within 1e-6, P = 1.2389e-9, converged; no listed end (A5.7); fixed start 2, 3 ends within 1e-6, P = 6.4909e-12, converged; fixed start 2, 3 ends within 1e-6, P = 6.7510e-12, converged |
| c, held out a and b | L0 | μ₀ = 0.4897 h⁻¹, κ = 0.1491 | 990.8631 | 2797.5691; 1697.2827 | 4494.8518 | – | – | 702.8565, 941.8298, 8.6260; 98.4560, 558.1689, 6.6502; 168.8048, 848.2630, 7.3404 | fixed start 2, 3 ends within 1e-6, P = 8.0697e-11, converged; no listed end (A5.7); fixed start 2, 3 ends within 1e-6, P = 2.7569e-12, converged; fixed start 3, 3 ends within 1e-6, P = 4.6038e-12, converged |
| c, held out a and b | L1 | μ₀ = 0.3743 h⁻¹, κ = 0.1050, c_μ = 1.0000 (on bound) | 34.6639 | 175.4063; 104.6004 | 280.0067 | yes | 956.1992 | 602.9089, 2290.8994, 10.9769; 193.4741, 1696.6250, 10.3761; 232.6481, 2334.2736, 10.7516 | fixed start 2, 4 ends within 1e-6, P = 9.0122e-12, converged; no listed end (A5.7); fixed start 2, 3 ends within 1e-6, P = 9.8530e-13, converged; fixed start 3, 3 ends within 1e-6, P = 1.3632e-11, converged |
| c, held out a and b | L2 | μ₀ = 0.3794 h⁻¹, κ = 0.1065, c_μ = 1.0000 (on bound), β = -0.0973 | 34.6103 | 168.5364; 101.0241 | 269.5605 | yes | 0.0535 | 607.6862, 2237.9585, 10.9964; 194.2208, 1686.6271, 10.4022; 231.7509, 2394.5062, 10.7745 | fixed start 2, 4 ends within 1e-6, P = 2.9007e-10, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 2.4173e-12, converged; fixed start 3, 3 ends within 1e-6, P = 5.7360e-11, converged |

### Band of Section 2.4

Best accepted rung of the primary ladder (μ₀ = 0.2996 h⁻¹, κ = 0.0687, c_μ = 0.9771), its fits on runs a, b and c.

| Run | Bin centre (h) | ȳ (cps) | C̄ (cps) | ȳ − C̄ (cps) | U (cps) |
|---|---|---|---|---|---|
| a | 1.5000 | 161.9989 | 152.6885 | 9.3104 | 0.5096 |
| a | 2.5000 | 165.8306 | 171.8952 | -6.0647 | 3.6437 |
| a | 3.5000 | 184.5339 | 199.7125 | -15.1786 | 11.4939 |
| a | 4.5000 | 221.7261 | 238.0437 | -16.3176 | 25.6571 |
| a | 5.5000 | 286.2686 | 289.9147 | -3.6461 | 49.5080 |
| a | 6.5000 | 376.8839 | 359.3420 | 17.5419 | 87.3784 |
| a | 7.5000 | 480.8656 | 451.2689 | 29.5967 | 144.6897 |
| a | 8.5000 | 597.3342 | 571.0896 | 26.2446 | 182.1043 |
| a | 9.5000 | 744.6686 | 722.6080 | 22.0606 | 130.4931 |
| a | 10.5000 | 876.5206 | 899.7627 | -23.2421 | 89.0527 |
| a | 11.5000 | 916.9994 | 1045.3455 | -128.3461 | 88.9209 |
| a | 12.5000 | 854.3139 | 814.6020 | 39.7119 | 79.5047 |
| a | 13.5000 | 189.2056 | 193.7409 | -4.5353 | 15.7681 |
| a | 14.5000 | 129.5117 | 116.4001 | 13.1116 | 13.6172 |
| a | 15.5000 | 111.6439 | 115.3006 | -3.6567 | 19.9119 |
| a | 16.5000 | 104.1958 | 115.1455 | -10.9497 | 26.4350 |
| a | 17.5000 | 104.5031 | 115.0131 | -10.5100 | 31.9520 |
| a | 18.5000 | 111.0192 | 114.8926 | -3.8735 | 35.4127 |
| a | 19.5000 | 116.2683 | 114.7825 | 1.4858 | 38.1927 |
| a | 20.5000 | 118.9361 | 114.6814 | 4.2547 | 39.4828 |
| a | 21.5000 | 119.3525 | 114.5883 | 4.7642 | 40.1479 |
| a | 22.5000 | 117.1958 | 114.5022 | 2.6936 | 40.9564 |
| b | 1.5000 | 201.9022 | 190.1275 | 11.7747 | 1.7771 |
| b | 2.5000 | 205.5172 | 207.7608 | -2.2435 | 7.3327 |
| b | 3.5000 | 229.7522 | 237.6626 | -7.9104 | 16.8140 |
| b | 4.5000 | 270.4097 | 280.9992 | -10.5895 | 30.8191 |
| b | 5.5000 | 338.2647 | 340.9970 | -2.7323 | 49.5870 |
| b | 6.5000 | 435.9550 | 422.3302 | 13.6248 | 70.1171 |
| b | 7.5000 | 555.3372 | 531.0066 | 24.3306 | 58.6264 |
| b | 8.5000 | 700.3742 | 673.9987 | 26.3755 | 36.4419 |
| b | 9.5000 | 888.3350 | 857.5909 | 30.7441 | 161.8449 |
| b | 10.5000 | 1105.3072 | 1080.8264 | 24.4809 | 283.0816 |
| b | 11.5000 | 1224.2186 | 1305.9547 | -81.7360 | 329.6213 |
| b | 12.5000 | 1242.1789 | 1278.9824 | -36.8035 | 227.2623 |
| b | 13.5000 | 448.3542 | 447.3089 | 1.0452 | 37.2081 |
| b | 14.5000 | 157.9981 | 139.5090 | 18.4891 | 8.6549 |
| b | 15.5000 | 129.2744 | 132.6688 | -3.3944 | 19.4720 |
| b | 16.5000 | 118.1333 | 132.1606 | -14.0273 | 28.9246 |
| b | 17.5000 | 115.4578 | 131.7550 | -16.2972 | 36.3179 |
| b | 18.5000 | 120.9667 | 131.3863 | -10.4196 | 40.5172 |
| c | 1.5000 | 598.7314 | 481.6714 | 117.0600 | 1.2642 |
| c | 2.5000 | 464.0703 | 431.3001 | 32.7702 | 7.6627 |
| c | 3.5000 | 407.9619 | 418.3724 | -10.4105 | 21.9055 |
| c | 4.5000 | 392.3953 | 429.5603 | -37.1650 | 45.8171 |
| c | 5.5000 | 418.4467 | 462.4561 | -44.0094 | 84.6442 |
| c | 6.5000 | 483.8633 | 518.7106 | -34.8473 | 142.2870 |
| c | 7.5000 | 577.7889 | 602.3515 | -24.5626 | 216.3427 |
| c | 8.5000 | 703.6956 | 718.9916 | -15.2960 | 235.4123 |
| c | 9.5000 | 875.3300 | 874.4696 | 0.8604 | 208.4300 |
| c | 10.5000 | 1103.5531 | 1070.2819 | 33.2712 | 225.8503 |
| c | 11.5000 | 1338.2886 | 1284.4695 | 53.8191 | 297.8531 |
| c | 12.5000 | 1547.2483 | 1362.7827 | 184.4656 | 396.6720 |
| c | 13.5000 | 702.5231 | 710.6113 | -8.0883 | 200.1830 |
| c | 14.5000 | 213.8181 | 224.0816 | -10.2636 | 33.4245 |
| c | 15.5000 | 159.2722 | 202.0512 | -42.7790 | 32.9632 |
| c | 16.5000 | 134.5697 | 197.9360 | -63.3662 | 39.4582 |

### Band of F (A5.8)

R = 0.0057 lies in the row 0.01: SD = 21 cps, F− = 34.87937116815307 cps, F+ = 118.87937116815307 cps. T_e, t0 and s are those of the S2 calibration. The band adds output and decides nothing.

#### At F− = 34.87937116815307 cps

| Test | Statistic | Pass | Fail | Verdict | Not computable |
|---|---|---|---|---|---|
| T3 | D_b = 0.840944793430126; Omega_b = 0.10460247044084947; D_c = 0.8214491835959588; Omega_c = 0.06621057698576471 | D_r > 0.5 and Omega_r < 0.1 in both runs | D_r <= 2 Omega_r + 0.1 in either run | inconclusive |  |
| T5 | Lambda_a = 0.11759137802795712; Lambda_b = 0.15222226136122918; Lambda_c = 0.5107364764218654; (t_d,a = 12.916666666666666 h; λ_a = 0.049894907107311794 h⁻¹; Â_a = 174.8838 cps; t_d,b = 13.25 h; λ_b = 0.06296416985777285 h⁻¹; Â_b = 234.0158 cps; t_d,c = 13.333333333333334 h; λ_c = 0.20993716591861608 h⁻¹; Â_c = 874.5510 cps) | Lambda_r >= 0.85 in all three | Lambda_r < 0.85 in two or more | fail |  |
| T9 (i) | fall of chi2_b + chi2_c = 2522.3307936796346; fall of chi2_b = 1652.4702775625494; fall of chi2_c = 869.8605161170849 | L1 earns its place | L1 does not | pass |  |
| T9 (ii) | ĉ_μ = 0.95364981476259 | ĉ_μ from the L1 fit on run a > 0.8 | ĉ_μ <= 0.8 | pass |  |
| T9 (iii) | fall of chi2_b + chi2_c = 2.116042443586622; fall of chi2_b = -3.333905592247575; fall of chi2_c = 5.449948035834211; (rung L2 on top of L1) | L2 (or L0+β if L1 fails) does not earn its place | it earns its place | pass |  |
| T9 (iv) | β̂ = -0.13889252925159 | β̂ from run a, c_mu and β free, in [0, 2] | β̂ outside [0, 2] | fail |  |
| T10 | rho = 0.06679285778412263 | rho <= 0.10 | rho > 0.20 | pass |  |
| T11 | E/D = 0.017577192259052528; t_inj (h) = 12.112777777777778; t_d (h) = 13.666666666666666 | E/D <= 0.1 | E/D > 0.3 | pass |  |
| T13 | ȳ(last hour) (cps), a = 115.50555555555556; ȳ(last hour) (cps), b = 125.48055555555555; ȳ(last hour) (cps), c = 130.6575; ȳ(last hour) (cps), 0.1 mM = 111.67666666666666; ȳ(last hour) (cps), 1 mM = 94.40872464573492; (F = 34.87937116815307 cps) | ȳ(last hour) >= 0.9 F in every file | < 0.8 F in any file | pass |  |

| Calibration run | Rung | Shape, fitted on the calibration run | chi2, calibration | chi2, held out | Sum held out | Earns its place | Fall of chi2 on the calibration run | A, G (cps), t_half (h): calibration; held out | Search (A4.8, A5.5) and listed ends (A5.7): calibration; held out |
|---|---|---|---|---|---|---|---|---|---|
| a, held out b and c | L0 | μ₀ = 0.4442 h⁻¹, κ = 0.1498 | 2791.8401 | 1693.8745; 989.1761 | 2683.0506 | – | – | 149.2228, 589.0636, 6.5326; 217.1004, 882.6973, 7.2706; 757.0576, 976.1286, 8.5589 | fixed start 3, 3 ends within 1e-6, P = 9.2968e-10, converged; no listed end (A5.7); fixed start 3, 3 ends within 1e-6, P = 8.3981e-12, converged; fixed start 2, 3 ends within 1e-6, P = 1.3170e-11, converged |
| a, held out b and c | L1 | μ₀ = 0.2793 h⁻¹, κ = 0.0607, c_μ = 0.9536 | 29.0878 | 41.4042; 119.3156 | 160.7198 | yes | 2762.7523 | 61.5158, 1541.3719, 9.8464; 93.1194, 1961.9177, 10.1891; 549.9673, 1861.6365, 10.4334 | fixed start 3, 3 ends within 1e-6, P = 7.0420e-13, converged; no listed end (A5.7); fixed start 3, 3 ends within 1e-6, P = 8.6958e-12, converged; fixed start 2, 2 ends within 1e-6, P = 7.5293e-11, converged |
| a, held out b and c | L2 | μ₀ = 0.2884 h⁻¹, κ = 0.0654, c_μ = 0.9600, β = -0.1389 | 27.1785 | 44.7381; 113.8656 | 158.6038 | no | 1.9094 | 76.5040, 1528.5355, 9.9227; 100.9401, 2042.8435, 10.2600; 567.6768, 1812.5464, 10.4984 | nested start from L1, 4 ends within 1e-6, P = 1.6585e-11, converged; no listed end (A5.7); fixed start 2, 3 ends within 1e-6, P = 1.9987e-12, converged; fixed start 3, 2 ends within 1e-6, P = 3.3581e-11, converged |

#### At F+ = 118.87937116815307 cps

| Test | Statistic | Pass | Fail | Verdict | Not computable |
|---|---|---|---|---|---|
| T3 | D_b = 0.9059102488969547; Omega_b = 0.10460247044084947; D_c = 0.869406996540538; Omega_c = 0.06621057698576471 | D_r > 0.5 and Omega_r < 0.1 in both runs | D_r <= 2 Omega_r + 0.1 in either run | inconclusive |  |
| T5 | Lambda_a = 0.12232442700460706; Lambda_b = 0.15787434714316986; Lambda_c = 0.5374716547632328; (t_d,a = 12.916666666666666 h; λ_a = 0.051903175425828826 h⁻¹; Â_a = 64.2045 cps; t_d,b = 13.25 h; λ_b = 0.06530205976981603 h⁻¹; Â_b = 123.3365 cps; t_d,c = 13.333333333333334 h; λ_c = 0.2209266053466302 h⁻¹; Â_c = 763.8717 cps) | Lambda_r >= 0.85 in all three | Lambda_r < 0.85 in two or more | fail |  |
| T9 (i) | fall of chi2_b + chi2_c = 2580.7614829037425; fall of chi2_b = 1670.7819576560855; fall of chi2_c = 909.9795252476569 | L1 earns its place | L1 does not | pass |  |
| T9 (ii) | ĉ_μ = 1 | ĉ_μ from the L1 fit on run a > 0.8 | ĉ_μ <= 0.8 | pass |  |
| T9 (iii) | fall of chi2_b + chi2_c = -53.62403978889442; fall of chi2_b = -35.33559363729481; fall of chi2_c = -18.288446151599615; (rung L2 on top of L1) | L2 (or L0+β if L1 fails) does not earn its place | it earns its place | pass |  |
| T9 (iv) | β̂ = -0.8863364412626162 | β̂ from run a, c_mu and β free, in [0, 2] | β̂ outside [0, 2] | fail |  |
| T10 | rho = 0.008864903000274038 | rho <= 0.10 | rho > 0.20 | pass |  |
| T11 | E/D = 0.015467807605595772; t_inj (h) = 12.112777777777778; t_d (h) = 13.666666666666666 | E/D <= 0.1 | E/D > 0.3 | pass |  |
| T13 | ȳ(last hour) (cps), a = 115.50555555555556; ȳ(last hour) (cps), b = 125.48055555555555; ȳ(last hour) (cps), c = 130.6575; ȳ(last hour) (cps), 0.1 mM = 111.67666666666666; ȳ(last hour) (cps), 1 mM = 94.40872464573492; (F = 118.87937116815307 cps) | ȳ(last hour) >= 0.9 F in every file | < 0.8 F in any file | fail |  |

| Calibration run | Rung | Shape, fitted on the calibration run | chi2, calibration | chi2, held out | Sum held out | Earns its place | Fall of chi2 on the calibration run | A, G (cps), t_half (h): calibration; held out | Search (A4.8, A5.5) and listed ends (A5.7): calibration; held out |
|---|---|---|---|---|---|---|---|---|---|
| a, held out b and c | L0 | μ₀ = 0.5625 h⁻¹, κ = 0.2377 | 2803.6749 | 1699.6851; 993.4422 | 2693.1274 | – | – | 44.7894, 528.8753, 6.7372; 117.8112, 815.4914, 7.3787; 644.8993, 910.4076, 8.6546 | fixed start 2, 3 ends within 1e-6, P = 3.2573e-10, converged; no listed end (A5.7); fixed start 1, 3 ends within 1e-6, P = 1.9083e-11, converged; fixed start 1, 3 ends within 1e-6, P = 3.9519e-13, converged |
| a, held out b and c | L1 | μ₀ = 0.3443 h⁻¹, κ = 0.0878, c_μ = 1.0000 (on bound) | 43.5852 | 28.9031; 83.4627 | 112.3659 | yes | 2760.0897 | 0.0000 (on bound), 1621.4648, 10.2364; 46.6425, 2196.1192, 10.6102; 478.6960, 2087.5012, 10.8443 | fixed start 2, 3 ends within 1e-6, P = 4.7371e-12, converged; no listed end (A5.7); fixed start 3, 3 ends within 1e-6, P = 7.9952e-12, converged; fixed start 1, 3 ends within 1e-6, P = 2.9595e-12, converged |
| a, held out b and c | L2 | μ₀ = 0.3414 h⁻¹, κ = 0.0710, c_μ = 1.0000 (on bound), β = -0.8863 | 26.8160 | 64.2387; 101.7512 | 165.9899 | no | 16.7692 | 0.0000 (on bound), 1347.6948, 10.3576; 28.4006, 2403.1570, 10.6912; 495.7071, 1511.7474, 10.8838 | fixed start 1, 3 ends within 1e-6, P = 3.9095e-12, converged; no listed end (A5.7); fixed start 2, 3 ends within 1e-6, P = 7.1276e-12, converged; fixed start 2, 2 ends within 1e-6, P = 1.0408e-11, converged |

#### Flags

- T13 at F+: fail (at F̂: pass)

## C. What the specification says each outcome means

Quoted or closely paraphrased from the specification, with the section or entry named. Nothing here is added to what the specification says. Section 6.1: 'An "inconclusive" band lies between pass and fail wherever both are given.' A3.2 (e): "not computable" is the outcome "neither passed nor failed".

**Standing of this run against the first (A4.10, A5.12).**

- A4.10: the verdicts of T9 (iii) and T9 (iv) of the first run, with their statistics, are withdrawn: "They rest on the fit or fits shown not to be at their minimum."
- A4.10: every output of the ladders of the first run, namely every row of the rung-score table in all three ladders, the row of the fit made for T9 (iv) alone where present, the statistics and verdicts of T9 (i) and T9 (ii), the band of Section 2.4 with its heading, and the line of control breaches, is "Superseded by the second run, both values kept on record". "T9 (i) and (ii) are not withdrawn. They are superseded like the rest of the ladder output. The second run restates them under the amended search. If a verdict of (i) or (ii) changes, or becomes not computable under A4.7, that is reported as such, with the χ² of the fits concerned in both runs."
- A5.12 (changing A4.10): no longer expected identical are the S2 calibration line, the statistics and verdicts of T3, T5, T10, T11 and T13, and those of T7 wherever a file has t̂_s above 10⁴ s. "A difference is reported with both values and is not a fault." T1, T2, T4, T6, T8, T12, the rest of T7 and the table of checksums stay expected identical; under A4.10 a difference there "is unexpected and is reported as a fault, to be explained before the second run is read". "A rise is unexpected" no longer holds: "A rise is reported, not as a fault." The ladder output stays superseded as A4.10 says.
- The comparison with the first run is made in `comparison-with-first-run.md`, not here.
- The cost (Amendment 4): Section 6 tagged T9 (iii) and (iv) blind; "That no longer holds for any rerun. Their first outcome has been seen, and the search that will decide them again was changed after it was seen. A reader may weigh the T9 (iii) and (iv) of the second run accordingly. The same applies to every statistic of the second run that changes because of this amendment (A4.10)." Amendment 5: "A reader may weigh accordingly any result that changes because of them (A5.12)." Section 6 "is not edited, and its tags stand as the record of what was blind when it was written."

**S2 calibration (Section 4.3, A5.3).** It "supplies the F, T_e and t₀ used everywhere else, Section 6 included". The fit is marked converged (A5.3). Section 7: F is constrained by this dataset "yes, as a sum"; "D and b_∞ are not separable: no dark file"; T_e, t₀ only "weakly": "the floor trades against T_e". The fractional RMS (0.0057) did not exceed 0.05, so s stays 0.05 (Section 4.3; the output prints s = 0.0500).

**T1 — fail.** Section 6.2 fail condition: "χ²/dof ≤ 2 for (i), or > 2 for (ii)". The output meets the first fail clause: chi2/dof (i) = 1.341919771394134 is ≤ 2; chi2/dof (ii) = 0.09937923074528922 is not > 2. Blindness: "seen (window means)". Reading note A5.11: "With no noise, a single exponential fitted to an Eq. 6 series has χ²/dof below 2 at s = 0.02 … At 1 % scatter or less, therefore, T1 fails by clause (i) although the truth is not a single exponential … A fail of T1 by clause (i) at a scatter of 1 % or below carries no information about the kernel." (The note is stated in terms of the scatter of the series; the output reports the fractional RMS of the S2 fit, not a scatter level.) Section 7: the kernel family (flat barrier spread against two stores) is not constrained by this dataset. Section 10: the specification "does not claim that a broad distribution of barriers exists in the medium or in cells".

**T2 — pass.** Section 6.2: "The transient has the same shape at eightfold amplitude … Linear store with common history: R_c = R_S2. (Logarithmic decay gives 2.2, a 1/t decay 3.5.)" Runs a and b are "reported only, because their transient is no larger than the cell signal by 2.5 h". Blindness: blind.

**T3 — inconclusive.** Section 6.2: "Density and first-order oxygen cannot produce the drop"; the pass condition (D_r > 0.5 and Ω_r < 0.1 in both runs) would mean "density with oxygen is then rejected, as predicted"; the fail condition is D_r ≤ 2Ω_r + 0.1 in either run. In the output, Omega_b = 0.10460247044084947 is not < 0.1, so the pass condition is false; D_r ≤ 2 Omega_r + 0.1 holds in neither run, so the fail condition is false; the outcome lies in the inconclusive band of Section 6.1. Blindness: "figure-level; formalises the paper's remark that oxygen was still present. Caveat: Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." Notes on what the tests can show (Section 6.2, "Oxygen scaling"): "The dataset has no oxygen manipulation." Section 10: the specification "does not claim that oxygen modulates emission in these runs, or that the probe reading is an independent input."

**T4 — pass.** Section 6.2: "Growth arrest marks the drop." Blindness: "figure-level for the mean curve; blind per run". A1.3: the probe clock is "assumed to share its zero with the photon file of the same run (unsupported assumption …). An offset would enter test T4 one for one". A3.25 / A1.23: |t_pH − t_d| can take only the values 2.5, 7.5, 12.5, 17.5 min and so on; "The reading taken makes a pass of T4 slightly harder and a fail slightly easier."

**T5 — fail.** Section 6.2 blindness: "figure-level. The theorist's reading of Fig. 4a gives roughly 0.3 h⁻¹ × 13 h / 5.48 ≈ 0.7, so **a fail is expected**". Note T5 (Section 6.2): "If Λ < 0.85, emission grows more slowly than the cell number must. The readings are: per-cell emission falls during growth (oxygen, or the N² term through turbidity); or growth slows well before arrest (κ not small), in which case L1 with c_μ near 1 predicts exactly this, because emission then follows the growth rate; or N_max of the photon runs is far below that of S4. T5 cannot choose between them. It is kept because the linear-density, constant-per-cell reading is the baseline, and the baseline should be seen to fail if it does." Section 10: "one (T5) is expected to fail". Section 4.5 (A1.19): where the cells already emit between 0.5 h and 2 h, Â_r is too large and λ_r, Λ_r come out higher, "the direction of a pass of T5".

**T6 — inconclusive.** Section 6.2: the pass band 0.7 ≤ q ≤ 1.3 is "linear response between 10⁷ and 10⁸ cells mL⁻¹"; fail is q < 0.5 or q > 1.5. Blindness: "blind as to q; the paper states only that the signal rises up to 10⁸ and falls at 10⁹".

**T7 — pass.** Section 6.2: "Time since perturbation." Pass: "p ≤ 1.3 in at least 10 of 12 files, and the exponential has χ²/dof > 2 in at least 10"; fail: "median p ≥ 1.7 (recombination-limited), or the exponential is acceptable in more than 2 files". Blindness: "seen for the first 30 s of file a; blind otherwise". No p is reported as not computable under A5.6. Reading note A5.11 ("p and the 10-row baseline"): the Poisson error of B "accounts for three quarters or more of the variance of p̂" on public power-law truths with no scatter; "p also assumes that the late level returns to B, since the fit has no free level. A late level that differs from B by an amount comparable with the net signal at the end of the window biases p̂." Section 7 / Section 10: the kernel family is not identified; no broad barrier distribution is claimed.

**T8 — not computable.** A1.21: "b in T8, if ȳ(200–400 s after peak) − B or peak − B is not positive in any of the 12 files, in which case no file is dropped"; "The statistic is reported as not computable, together with the values that made it so." A3.2 (e): the outcome is "neither passed nor failed". Section 6.2 caveat: "amplitude varies mainly through cell number, which also changes the chemistry."

**T9 (i) — pass** (L1 earns its place in the primary ladder). Section 6.2: "Predicted: (i) L1, growth coupling, earns its place". Blindness: "(i) and (ii) figure-level". Section 4.3, on the synthetic study: "the rule separates L1 from L0 reliably and does not accept a spurious oxygen term in this order." "How coarse: there are two held-out runs. The rule can show that a rung fails to transfer; it cannot give a significance level." Standing: superseded output of the first run, restated here (A4.10).

**T9 (ii) — pass.** Section 6.2: "(ii) ĉ_μ from run a exceeds 0.8". Figure-level. Section 7: c_μ is constrained "for 1 − c_μ as the ratio of post-drop to pre-drop net level, if the store is negligible (T10)"; "It trades against any error in F." A5.11: on synthetic series "ĉ_μ > 0.8 was never met falsely: 0 of 390 ladders with true c_μ ≤ 0.5." Standing: superseded output of the first run, restated here (A4.10).

**T9 (iii) — pass** (L2 does not earn its place in the primary ladder). Section 6.2: "**(iii) has low power**: it can fail only if β is about 1 or more (Section 4.3), so a pass says little." Section 4.3: "A verdict 'L2 does not earn its place' therefore means 'β is below about 1', not 'oxygen has no effect'." and "The reading 'β is below about 1' for a failed L2 still rests on the spec-coder's study alone." A5.11: "A pass of T9 (iii), L2 not earning its place, is therefore consistent with any β below about 0.5 with this synthetic probe, and cleaner data do not lower that threshold. A real probe with less independent variation gives a higher threshold." Blindness: tagged blind in Section 6; Amendment 4 ("The cost") says that tag no longer holds for any rerun. The first run's verdict of (iii) is withdrawn (A4.10).

**T9 (iv) — fail** (β̂ outside [0, 2]). β̂ is read from "the L2 calibration fit if L1 earns its place" (A4.7, A6.11); the output's L2 row on run a gives β = -0.4576. Section 6.2: the prediction is that β̂ "lies in [0, 2]"; the fail condition is "the opposite of each". Section 6.2 (T3): "The lower limit β ≥ 0 is the mechanistic range of Section 2.1; a negative β, for which a rise in pO₂ lowers emission, is outside this bound." A5.11 ("T9 (iv) when β is 0"): "A true β of 0 lies on an end of [0, 2], so β̂ falls on either side about equally … A pass or fail of (iv) at a β̂ near 0 says little." (The note does not say how near; the output gives β̂ = -0.4576264673839577 at F̂, -0.13889252925159 at F− and -0.8863364412626162 at F+.) Section 7: β is constrained "only if about 1 or more"; "Collinear with growth in run b (0.9). The probe gain differs between runs and its zero is assumed. Oxygen is consumed by the cells, so the reading is partly an effect of the state the model is trying to explain." Section 10: no claim that oxygen modulates emission. Blindness: as for (iii). The first run's verdict of (iv) is withdrawn (A4.10).

**T10 — pass.** Section 6.2: "Predicted: no large store." Blindness: "figure-level: Fig. 4b suggests ρ of a few per cent, so a pass is expected. A light leak at injection would raise ρ, so it cannot produce a false pass." Section 7: "T10 gives a bound, not an estimate" of the store share.

**T11 — pass.** Section 6.2: "No overshoot after a small antioxidant dose … Eq. 9 destroys intermediates, so E ≈ 0." Blindness: "figure-level: the 0.1 mM trace peaks above the control trace, but run-to-run peaks differ by 30 %, so the outcome is open". A1.23: the windows lost to the injection gap "would have added to D, so the reading taken can only raise E/D, which works against a pass of T11." Section 6.2 note "Antioxidant dose scaling": "Not testable" with these two doses; "T10 and T11 test other consequences."

**T12 — pass.** Section 6.2: "Restoring the growth-limiting resource restores emission." Blindness: "the paper reports 'a temporary increase'; the spec-coder's scan found no step above about 17 cps on a base near 45 cps, so **a fail or an inconclusive result is likely**. Caveat: the supplement says the measurement was interrupted several times for cell counts and the file shows no gaps, so its time axis may be spliced." Section 10: "one (T12) is likely to" fail; the specification "does not claim that glucose is the resource whose exhaustion causes the drop." Section 7: the identity of the limiting resource is not constrained; "T12 tests glucose re-supply in a different vessel, with an unmarked addition time."

**T13 — pass at F̂; flagged at F+.** Section 6.2: "One floor for all bioreactor files." Blindness: "seen: last-hour levels are 94–131 cps against about 91 cps at the end of S2".

**Rung decisions and the band of Section 2.4.** As the output gives them: primary ladder (run a calibrates), L1 earns its place: yes; L2: no. Secondary, run b calibrates: L1 yes, L2 yes. Secondary, run c calibrates: L1 yes, L2 yes. Section 4.3: the secondary ladders (calibrated on runs b and c) are "reported but not decisive"; "In the secondary ladders the listed ends are reported and decide nothing." A4.7 / A6.4: the band of Section 2.4 rests on the fits of the best accepted rung on runs a, b and c and is reported only when the best rung is known and those fits are converged.

**Band of F (A5.8).** "Nothing formed at F− or F+ is a verdict. The band of F changes no verdict, and a flag is not a verdict." Amendment 5, check run (B), on synthetic chains: "A flag marks a verdict within reach of the uncertainty of F." The band table "describes the scatter of F̂ under this generator, not under a misfit" (Amendment 5, Limits).

## D. Consistency with prior exposure

Quantities that Section A or Section 6 of the specification lists from the earlier look at the files, set beside the same quantity in the output. Where the output does not show the quantity, it is not compared.

| Quantity (where listed) | Listed | Output (`run.stdout` / `check.stdout`) | Agree? |
|---|---|---|---|
| Structural table (Section A, from PR #4) | the table of Section A | `check.stdout`, identical to the table in PR #4 | yes |
| 1 h bins each run brings to scoring (Section A) | 22, 18 and 16 for runs a, b and c | band of Section 2.4: 22 rows for run a (1.5000–22.5000 h), 18 for run b (1.5000–18.5000 h), 16 for run c (1.5000–16.5000 h) | yes |
| 1 h bins of S2 kept (Section A table) | 16 | S2 calibration: "16 bins of 1 h" | yes |
| Time of the steepest 5-min drop per run (Section A) | 12.92, 13.25, 13.33 h | T5: t_d,a = 12.916666666666666 h; t_d,b = 13.25 h; t_d,c = 13.333333333333334 h | yes, to the two decimals listed |
| Last-hour levels (Section A) | 116, 125, 131 cps for a, b, c; 112 and 94 cps for the ascorbate runs | T13: 115.50555555555556, 125.48055555555555, 130.6575, 111.67666666666666 (0.1 mM), 94.40872464573492 (1 mM) | yes, to the whole cps listed |
| Last-hour levels (Section 6.2, T13) | 94–131 cps | as above | yes |
| Injection gap, 0.1 mM file (Section A) | zero-count block at 12.11–12.16 h | T11: t_inj (h) = 12.112777777777778 | yes, start within the listed block |
| T5 (Section 6.2, blindness cell) | "roughly 0.3 h⁻¹ × 13 h / 5.48 ≈ 0.7" (the theorist's reading of the published Fig. 4a) | T5: λ_a = 0.050859895573784224 h⁻¹, λ_b = 0.06409918850245819 h⁻¹, λ_c = 0.21527275492044404 h⁻¹; t_d,a = 12.916666666666666 h, t_d,b = 13.25 h, t_d,c = 13.333333333333334 h; Lambda_a = 0.11986564468426181, Lambda_b = 0.1549662839564835, Lambda_c = 0.5237169313808757 | t_d agrees with "13 h" to the hour; λ and Λ do not agree: every output value is below the listed one. The listed figure is a reading of the published figure; the output is per run, from the files. |
| T10 (Section 6.2, blindness cell) | "Fig. 4b suggests ρ of a few per cent" | T10: rho = 0.03870077518228709 | yes |
| Fenton file "a" (Section 3.4, disclosure) | "the values are roughly consistent with p ≈ 0.8" (a reading of printed numbers over the first 30 s after injection, "not a fit") | T7: p_a = 0.9805343096228354 (fit over 1–400 s after the peak bin) | differ: 0.9805343096228354 against about 0.8, over different windows |
| Start level of run c (Section A) | about 1600 cps | not shown: the output gives no value before 1 h; its earliest value for run c is the 1–2 h bin mean, 598.7314 cps | not compared (different window) |
| S2 window means, peak 5-min means of runs a and b, pO₂ ranges and values at the drop, Fano factors, Fenton injection indices, peak positions and pre-injection means, S3 base level and step scan, ascorbate means before and after injection, correlations with probe columns (Section A) | as listed there | not shown by the output | not compared |

Disagreements: T5, where λ and Λ in every run are below the listed reading of about 0.3 h⁻¹ and 0.7; and the T7 exponent of Fenton file "a", 0.9805343096228354 from the fit against the listed reading p ≈ 0.8, formed over different windows. No other quantity the output shows disagrees with what is listed.

## E. Limits

- One dataset, from one laboratory ([Vahalova2021] and its Zenodo record), with three bioreactor runs, two ascorbate files, one medium file (S2), one flask file (S3) and twelve Fenton files.
- The simulator and the model it fits are a hypothesis, not evidence (status line of the specification). A pass does not establish the model, and a fail does not establish an alternative. No outcome here confirms or refutes a mechanism.
- Section 10, what the specification does not claim: that the model is correct or that any coefficient has a mechanistic meaning beyond its definition; any claim about absolute photon yields, emitter identity or spectra; that a broad distribution of barriers exists; that glucose is the resource whose exhaustion causes the drop; that oxygen modulates emission in these runs, or that the probe reading is an independent input; that any coefficient transfers to other cell types; any claim about signalling, coherence or diagnostic use; the extension of Section 8 "is not supported by any emission data".
- Low power and figure-level tests, as the specification marks them: T9 (iii) "has low power … so a pass says little" (Section 6.2); T3, T5, T10, T11 and T9 (i), (ii) are tagged figure-level, T4 figure-level for the mean curve; T1, T7 (first 30 s of file a) and T13 are tagged seen (Section 6.2). Section 10: "Several tests are not blind; one (T5) is expected to fail and one (T12) is likely to." Section 4.3: the rule "cannot give a significance level".
- Amendments 4, 5 and 6 were written after the first real-data run existed. In the specification's words: Amendment 4 "was written AFTER the first real-data results had been seen"; Amendment 5 "was also written after the first real-data results had been seen"; Amendment 6 "was written after the first real-data run and before the second". Amendment 4: "These rules are changes made after the data were seen, and they are labelled as such." The blind tags of T9 (iii) and (iv) no longer hold for any rerun (Amendment 4, "The cost").
- Judgement calls recorded in the amendments: the choice of the polish and the convergence standard by the owner on 2026-12-03 (Amendment 4); the new constants of the polish and the tolerance 10⁻⁶, "also written after the data were seen" (Amendment 4); part of the synthetic conditions of the Amendment 4 and 5 studies "chosen after the output of the first run had been read" (Amendments 4 and 5); the constants of A5.2 to A5.8 "fixed by someone who had seen the output of the first run", with rule (b) of A5.3 settled from the check run's own records and three rules of A5.7 changed after external review (Amendment 5); "Which limits receive a rule, and which only a reading note, was decided after the first results had been seen: the owner chose among the options of the study" (Amendment 5); the change of order of execution in A6.6, a decision of the owner, not a reading (Amendment 6).
- The search for unrecorded readings (the lists of PR #12 and PR #14 that Amendment 6 writes into the specification) cannot be shown to be exhaustive.
- The S2 search and the ladder searches are the best the registered searches found; the convergence marks of A4.7 and A5.3 are a standard, not a proof of a global minimum ("It cannot see two starts that agree at the wrong minimum", Amendment 4).

## F. Anything unexpected in the run

- Errors: none. Exit status 0; `run.stderr` is empty.
- Warnings: none printed.
- Not computable: one row. "T8 | b: not computable | … | not computable | b: file d: ȳ(200-400 s) − B = -212.1328 is not positive". No other row at F̂, F− or F+ is not computable.
- Fits marked not converged: none. Every fit in the three ladders at F̂ and in the primary ladder at F− and F+ is marked converged, and the S2 calibration is marked "converged (A5.3)".
- Fits certified at κ = 10⁶ (A5.5): none is marked so.
- Listed ends (A5.7): every calibration fit reports "no listed end (A5.7)".
- Voided fits: "0 voided fits" (control breaches line).
- Flags of the band of F: one. "T13 at F+: fail (at F̂: pass)". The band row is 0.01 (R = 0.0057), F− = 34.87937116815307 cps, F+ = 118.87937116815307 cps.
- Values the driver marks with nothing, listed as numbers only: the power-law fits of T7 for files g, h, k and l report t_s = 7.9458e-6, 4.6746e-6, 6.4204e-7 and 1.2446e-6 s with A = 1.1789e7, 9.0587e7, 1.5750e7 and 8.4076e7; fit (ii) of T1 reports t0 = 0.000000000012119101252644867 h. The driver marks none of them.
- Values the output marks "on bound": t0 of the S2 calibration ("t0 = 0 (on bound) h"); c_μ = 1.0000 (on bound) in the L1 and L2 fits of the ladder calibrated on run c; at F+, c_μ = 1.0000 (on bound) in L1 and L2 and A = 0.0000 (on bound) on the calibration run in both.
