# First real-data run of the registered tests (Vahalová 2021), 2026-12-02

This directory records one run of the driver merged on `main` at a9d34e3 on the dataset of [Vahalova2021], as registered in `docs/model-spec.md` through Amendment 3. The simulator is a hypothesis. Nothing here is evidence that it is correct.

Files in this directory:

| File | Content |
|---|---|
| `build.txt` | Step 1: clean tree, HEAD, build log, binary SHA-256, toolchain, CPU, core count |
| `commands.txt` | Every command exactly as run |
| `check.stdout`, `check.stderr`, `check.exit` | Output of `check` |
| `run.stdout`, `run.stderr`, `run.exit`, `run.walltime` | Output of the one `run`: standard output, standard error (empty), exit status, wall time |

Every number below is copied from `run.stdout`, `check.stdout` or `build.txt`, or from the specification where marked.

## A. Provenance

- Run by: run-operator (Claude Opus 5.5 agent) in the Cadre room "ros-photon-sim: first real-data run (local, not pushed)". Checked by run-reviewer.
- Owner's approval: the repository owner approved this run on 2026-12-02 with the instruction "run once, keep the results local first" (relayed in the task for this room). The results are committed locally only and are not pushed.
- Date: 2026-12-02 (local time UTC−05:00; build at 2026-12-02T20:34:19-05:00).
- Worktree before the build: `git status --short` empty; HEAD a9d34e340456fe724c4db0f3ead227133f07ad32; no `target/` directory (fresh build).
- Build: `cargo build --release`, exit 0. Binary `target/release/ros-photon-sim`, SHA-256 `439f61d7fc6d5121c965e2d493cc55cb746c0021b5a739138a79cf2433f8c29e`.
- Toolchain: rustc 1.98.0 (88d9e12ae 2026-08-18); cargo 1.98.0 (797e8a9bc 2026-08-05).
- Machine: 13th Gen Intel(R) Core(TM) i7-13700KF; 24 cores (`nproc` and `nproc --all`).
- Structural check: the output of `check` is identical, byte for byte, to the table in the body of PR #4 (`diff` reported no difference). The driver was run only after that.
- Run: `run <dataset>`, once. Exit status 0, standard error empty, wall time 13.907 s.
- Provenance record written by the driver (verbatim):

- Build: git commit a9d34e340456fe724c4db0f3ead227133f07ad32
- Specification: docs/model-spec.md as amended through Amendment 3 (A3.1–A3.25)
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

- Build commit: a9d34e340456fe724c4db0f3ead227133f07ad32, with no `-dirty` mark.
- Specification: Amendment 3 (A3.1–A3.25), as the driver reports it.
- Dataset directory: before the build, `ls -la` of the dataset directory was run (see `commands.txt`). It showed the entry names and sizes of that directory only (`A1501-data.zip`, `Fig3`, `Fig4`, `Supplementary`); no file was opened.
- Input files: 22 files read; all 22 SHA-256 values are reported as "matches" against `data/README.md`. (`Fig4/4b/a_bioreactor_yeast-wt-YPD.csv`, the copy of run c named in Section A, is read by `check` but not by `run`.)
- Control breaches (A2.15): 0 voided fits, 0 checked points with no q, largest q 0.0000.
- Byte-identity check (step 4, run by run-reviewer, once): the same binary (SHA-256 re-checked before the run), the same argument, restricted to 4 logical CPUs (`taskset -c 0-3`) against the 24 of the first run. Exit 0; standard error empty (0 bytes); standard output identical to `run.stdout` under `cmp`, 14955 bytes, SHA-256 `4263c73677506d841bb8ee21350a8d8fba9b29d41f41c689ef5dfde3a4cdd4d8` for both. That output was written outside the worktree and is not copied here.

## B. Registered outcomes

As the driver wrote them. The Pass and Fail columns carry the registered thresholds of Section 6.2.

S2 calibration (Section 4.3):

F = 76.87929073052632, A = 76.48769448509094, T_e = 9.637749674842983 h, t0 = 0.00000000004761517494231987 h; chi2 = 0.2077 on 16 bins of 1 h; fractional RMS of the residuals = 0.0057; s for every cell-run fit = 0.0500

### Test outcomes

| Test | Statistic | Pass | Fail | Verdict | Not computable |
|---|---|---|---|---|---|
| T1 | chi2/dof (i) = 1.341919771394134; chi2/dof (ii) = 0.09937923074528922; (30 bins with data; (i) F = 92.5939, A = 73.3053, tau = 2.3751 h; (ii) F = 80.12298901867179, A = 78.64572266474013, T_e = 5.467977872496151 h, t0 = 0.000000000012119101252644867 h) | chi2/dof > 2 for (i) and <= 2 for (ii) | chi2/dof <= 2 for (i), or > 2 for (ii) | fail |  |
| T2 | R_c/R_S2 = 1.1838698770911116; R_S2 = 2.2719084255957975; R_c = 2.689643948572358; R_a (reported only) = -6.1938232161874485; R_b (reported only) = -33.21832884097001 | 0.67 <= R_c/R_S2 <= 1.5 | R_c/R_S2 < 0.5 or > 2 | pass |  |
| T3 | D_b = 0.872219427948606; Omega_b = 0.10460247044084947; D_c = 0.844747929618729; Omega_c = 0.06621057698576471 | D_r > 0.5 and Omega_r < 0.1 in both runs | D_r <= 2 Omega_r + 0.1 in either run | inconclusive |  |
| T4 | abs(t_pH − t_d), b = 0.20833350000000017; abs(t_pH − t_d), c = 0.12499983333333375; (t_pH,b = 13.0416665 h; t_pH,c = 13.2083335 h) | abs(t_pH − t_d) <= 0.25 h in both | > 0.5 h in either | pass |  |
| T5 | Lambda_a = 0.11986565778598078; Lambda_b = 0.15496630167614714; Lambda_c = 0.5237171796751996; (t_d,a = 12.916666666666666 h; λ_a = 0.05085990113294224 h⁻¹; Â_a = 119.5442 cps; t_d,b = 13.25 h; λ_b = 0.06409919583189805 h⁻¹; Â_b = 178.6762 cps; t_d,c = 13.333333333333334 h; λ_c = 0.21527285698130924 h⁻¹; Â_c = 819.2109 cps) | Lambda_r >= 0.85 in all three | Lambda_r < 0.85 in two or more | fail |  |
| T6 | q = 0.5951255245290157; Σ(0) = 33762.333333333336; Σ(10⁷) = 55500; Σ(10⁸) = 119335.66666666667 | 0.7 <= q <= 1.3 | q < 0.5 or q > 1.5 | inconclusive |  |
| T7 | median p = 0.8205896113985409; p_a = 0.9805343096228354; p_b = 0.7892331139213431; p_c = 0.8205896113985409; p_d = 1.7536128023426465; p_e = 1.40073846045394; p_f = 0.9197607814684583; p_g = 0.6099096253574761; p_h = 0.726095595112221; p_i = 0.5806738795557957; p_j = 1.0594188097089523; p_k = 0.565684714277316; p_l = 0.7052825525701716; exponential chi2/dof_a = 43.09865441491041; exponential chi2/dof_b = 116.87205110996456; exponential chi2/dof_c = 82.73750257980477; exponential chi2/dof_d = 30.864969748312866; exponential chi2/dof_e = 23.670658606358; exponential chi2/dof_f = 25.30451271271882; exponential chi2/dof_g = 115.86769531754771; exponential chi2/dof_h = 137.8459885310445; exponential chi2/dof_i = 51.91586280682391; exponential chi2/dof_j = 37.39774427172762; exponential chi2/dof_k = 113.89569344286963; exponential chi2/dof_l = 106.87926105913873; (a: A = 2671.3998, t_s = 3.2543 s, power-law chi2/dof = 4.5322, exponential A = 1263.4006, tau = 34.9060 s; b: A = 18144.0169, t_s = 0.1599 s, power-law chi2/dof = 2.1122, exponential A = 1684.2168, tau = 53.0346 s; c: A = 9154.1630, t_s = 0.4930 s, power-law chi2/dof = 0.9229, exponential A = 1814.5786, tau = 37.2079 s; d: A = 5950.7533, t_s = 7.1259 s, power-law chi2/dof = 23.1170, exponential A = 3962.8551, tau = 11.9177 s; e: A = 3590.6040, t_s = 8.5219 s, power-law chi2/dof = 6.8140, exponential A = 2330.2415, tau = 23.8900 s; f: A = 6792.1897, t_s = 1.7878 s, power-law chi2/dof = 2.2730, exponential A = 2925.9566, tau = 21.2234 s; g: A = 1.1789e7, t_s = 7.9458e-6 s, power-law chi2/dof = 7.7497, exponential A = 4323.3227, tau = 91.9000 s; h: A = 9.0587e7, t_s = 4.6746e-6 s, power-law chi2/dof = 5.3424, exponential A = 5516.4899, tau = 73.4639 s; i: A = 14985.9674, t_s = 0.3909 s, power-law chi2/dof = 16.9892, exponential A = 3859.6320, tau = 65.4456 s; j: A = 30185.4208, t_s = 0.4549 s, power-law chi2/dof = 8.9032, exponential A = 5836.1271, tau = 9.1262 s; k: A = 1.5750e7, t_s = 6.4204e-7 s, power-law chi2/dof = 4.3530, exponential A = 2614.8750, tau = 97.3241 s; l: A = 8.4076e7, t_s = 1.2446e-6 s, power-law chi2/dof = 1.2509, exponential A = 2707.3881, tau = 54.6970 s) | p <= 1.3 in at least 10 of 12 files, and the exponential has chi2/dof > 2 in at least 10 | median p >= 1.7, or the exponential is acceptable (chi2/dof <= 2) in more than 2 files | pass |  |
| T8 | b: not computable | 0.6 <= b <= 1.4 | b < 0.4 | not computable | b: file d: ȳ(200-400 s) − B = -212.1328 is not positive |
| T9 (i) | fall of chi2_b + chi2_c = 2556.308224850156; fall of chi2_b = 1668.974546317848; fall of chi2_c = 887.3336785323077 | L1 earns its place | L1 does not | pass |  |
| T9 (ii) | ĉ_μ = 0.9770825299863507 | ĉ_μ from the L1 fit on run a > 0.8 | ĉ_μ <= 0.8 | pass |  |
| T9 (iii) | fall of chi2_b + chi2_c = -8.246866667490764; fall of chi2_b = -3.7265647315819876; fall of chi2_c = -4.52030193590879; (rung L2 on top of L1) | L2 (or L0+β if L1 fails) does not earn its place | it earns its place | pass |  |
| T9 (iv) | β̂ = 0.316063538601808 | β̂ from run a, c_mu and β free, in [0, 2] | β̂ outside [0, 2] | pass |  |
| T10 | rho = 0.03870083060329349 | rho <= 0.10 | rho > 0.20 | pass |  |
| T11 | E/D = 0.01656964360875556; t_inj (h) = 12.112777777777778; t_d (h) = 13.666666666666666 | E/D <= 0.1 | E/D > 0.3 | pass |  |
| T12 | ratio, t_g = 16 h = 1.8860929019524915; ratio, t_g = 17 h = 2.2982347291749887 | ratio >= 1.5 for both t_g | ratio < 1.2 for both | pass |  |
| T13 | ȳ(last hour) (cps), a = 115.50555555555556; ȳ(last hour) (cps), b = 125.48055555555555; ȳ(last hour) (cps), c = 130.6575; ȳ(last hour) (cps), 0.1 mM = 111.67666666666666; ȳ(last hour) (cps), 1 mM = 94.40872464573492; (F = 76.87929073052632 cps) | ȳ(last hour) >= 0.9 F in every file | < 0.8 F in any file | pass |  |

### Rung scores

| Calibration run | Rung | Shape, fitted on the calibration run | chi2, calibration | chi2, held out | Sum held out | Earns its place | Fall of chi2 on the calibration run | A, G (cps), t_half (h): calibration; held out |
|---|---|---|---|---|---|---|---|---|
| a, held out b and c | L0 | μ₀ = 0.4964 h⁻¹, κ = 0.1854 | 2797.4391 | 1696.4909; 990.9764 | 2687.4673 | – | – | 98.4440, 558.6632, 6.6396; 169.0571, 848.9406, 7.3312; 702.6232, 943.2390, 8.6137 |
| a, held out b and c | L1 | μ₀ = 0.2996 h⁻¹, κ = 0.0687, c_μ = 0.9771 | 31.9972 | 27.5163; 103.6427 | 131.1590 | yes | 2765.4418 | 18.6936, 1545.0271, 9.9968; 57.2064, 2030.5194, 10.3512; 504.0382, 1919.5979, 10.5894 |
| a, held out b and c | L2 | μ₀ = 0.2959 h⁻¹, κ = 0.0706, c_μ = 0.9698, β = 0.3161 | 44.8408 | 31.2429; 108.1630 | 139.4059 | no | -12.8435 | 2.5243e-7, 1655.2357, 9.9059; 58.6791, 1946.1826, 10.2776; 485.7474, 2129.2833, 10.5392 |
| b, held out a and c | L0 | μ₀ = 0.3626 h⁻¹, κ = 0.0706 | 1686.9368 | 2803.6109; 998.5870 | 3802.1979 | – | – | 106.6602, 873.4697, 7.4610; 53.1351, 571.4988, 6.6592; 631.6402, 963.0723, 8.6579 |
| b, held out a and c | L1 | μ₀ = 0.3340 h⁻¹, κ = 0.1283, c_μ = 0.9859 | 8.5393 | 62.5155; 105.0710 | 167.5865 | yes | 1678.3974 | 87.0923, 2220.6262, 10.3661; 53.5213, 1681.4343, 10.0162; 521.4356, 2117.7611, 10.6255 |
| b, held out a and c | L2 | μ₀ = 0.3857 h⁻¹, κ = 0.1629, c_μ = 0.9928, β = -0.4308 | 6.9018 | 58.5752; 92.1658 | 150.7409 | yes | 1.6375 | 121.1744, 2638.5610, 10.5853; 95.2428, 1731.8372, 10.2546; 576.4797, 2025.4202, 10.8359 |
| c, held out a and b | L0 | μ₀ = 0.4897 h⁻¹, κ = 0.1491 | 990.8631 | 2797.5690; 1697.2820 | 4494.8509 | – | – | 702.8571, 941.8291, 8.6260; 98.4580, 558.1669, 6.6502; 168.8002, 848.2667, 7.3404 |
| c, held out a and b | L1 | μ₀ = 0.3819 h⁻¹, κ = 0.1115, c_μ = 1.0000 | 35.3104 | 172.9556; 101.1092 | 274.0649 | yes | 955.5527 | 610.0672, 2292.8298, 11.0014; 194.1362, 1732.3521, 10.3882; 233.7482, 2385.7361, 10.7646 |
| c, held out a and b | L2 | μ₀ = 0.3050 h⁻¹, κ = 0.0773, c_μ = 1.0000, β = 0.9060 | 47.1562 | 289.0479; 162.7569 | 451.8048 | no | -11.8459 | 538.6815, 2599.7943, 10.6952; 190.2190, 1671.9842, 10.0083; 239.2446, 1722.3518, 10.4123 |

Rung decisions of the primary ladder (calibration run a, held out b and c), from the "Earns its place" column: L1 yes; L2 no. The ladders calibrated on run b and on run c are secondary (Section 4.3). The band of Section 2.4 is in `run.stdout` and is not repeated here.

## C. What the specification says each outcome means

Only what the specification said before the data were seen. Section and amendment numbers refer to `docs/model-spec.md` at a9d34e3. Section 6.1: "An 'inconclusive' band lies between pass and fail wherever both are given." Verdicts follow the rule of A3.2 (e): pass if the pass condition is true; otherwise fail if the fail condition is true; "inconclusive" if both are false; otherwise "not computable".

S2 calibration. The fractional RMS of the S2 residuals is 0.0057, not above 0.05, so s stays at 0.05 for every cell-run fit (Section 4.3: s is raised only "if the 1 h-bin residuals of S2 about its fitted Eq. 1 have a fractional RMS above 0.05"). The calibration supplies F, T_e and t₀ "used everywhere else, Section 6 included" (Section 4.3, A1.12).

- **T1, fail.** Registered statement: "The medium transient is not a single exponential" (Section 6.2). The fail condition is "χ²/dof ≤ 2 for (i), or > 2 for (ii)"; it is met through (i), the single exponential, with χ²/dof ≤ 2. Section 6.2 gives no further reading of a T1 fail. Section 4.3 (A1.12): "Fit (ii) of test T1 has its own bins and its own s, and decides T1 only." Section 7 lists the kernel family (flat barrier spread against two stores) as **not** constrained by this dataset, for this reason, in full: "Spec-coder's synthetic S2 (30 logarithmic bins, free offset): a single exponential is rejected in every case (χ² 72–3400 at about 26 dof); a power law, a stretched exponential and two exponentials differ by Δχ² of about 4 at a 2 % floor and are separable only below about 1 %." Blindness: "seen (window means)".
- **T2, pass.** Registered statement: "The transient has the same shape at eightfold amplitude." Section 6.2: a linear store with common history gives R_c = R_S2; "Logarithmic decay gives 2.2, a 1/t decay 3.5" (values of R). Runs a and b are "reported only, because their transient is no larger than the cell signal by 2.5 h". Blindness: blind.
- **T3, inconclusive.** Registered statement: "Density and first-order oxygen cannot produce the drop." The pass condition (D_r > 0.5 and Ω_r < 0.1 in both runs) is "density with oxygen is then rejected, as predicted"; it is not met, because Ω_b is not below 0.1. The fail condition (D_r ≤ 2Ω_r + 0.1 in either run) is not met either. The outcome lies in the band between pass and fail (Section 6.1), so the registered rejection of density with oxygen is not reached. Section 6.2 caveat: "Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." Section 4.5: the reading taken for Ω_r "gives the larger Ω, which works against a pass of T3". Blindness: figure-level.
- **T4, pass.** Registered statement: "Growth arrest marks the drop." Section 4.5 (A1.23) states that under the reading taken |t_pH − t_d| can only be 2.5, 7.5, 12.5, 17.5 min and so on, and that this "makes a pass of T4 slightly harder and a fail slightly easier". Section 10: the specification "does not claim that glucose is the resource whose exhaustion causes the drop". Blindness: figure-level for the mean curve; blind per run.
- **T5, fail.** Section 6.2 registered that "a fail is expected" (figure-level), and Section 10 that T5 "is expected to fail". The notes under the tables give the readings of Λ < 0.85: "emission grows more slowly than the cell number must. The readings are: per-cell emission falls during growth (oxygen, or the N² term through turbidity); or growth slows well before arrest (κ not small), in which case L1 with c_μ near 1 predicts exactly this, because emission then follows the growth rate; or N_max of the photon runs is far below that of S4. T5 cannot choose between them. It is kept because the linear-density, constant-per-cell reading is the baseline, and the baseline should be seen to fail if it does." Section 4.5 states the direction of two neglected effects: the Â_r fit on 0.5–2 h can make λ_r and Λ_r higher (the direction of a pass) where cells already emit then, and, under A2.8, "where ȳ − F in those windows follows ℓ, or falls more slowly because the cells already emit, Â_r comes out lower and less transient is subtracted; λ_r and Λ_r are then lower, which is the direction of a fail of T5".
- **T6, inconclusive.** Registered statement: "Cell-number scaling of Fenton-induced emission." The pass condition, 0.7 ≤ q ≤ 1.3, is "linear response between 10⁷ and 10⁸ cells mL⁻¹"; q lies between the pass band and the fail condition (q < 0.5 or q > 1.5), in the inconclusive band of Section 6.1. Blindness: "blind as to q; the paper states only that the signal rises up to 10⁸ and falls at 10⁹".
- **T7, pass.** Registered statement: "Time since perturbation." Both members of the pass condition hold: p ≤ 1.3 in at least 10 of 12 files, and the exponential has χ²/dof > 2 in at least 10. The registered fail condition was "median p ≥ 1.7 (recombination-limited), or the exponential is acceptable in more than 2 files", with "acceptable" meaning χ²/dof ≤ 2 (A3.3). Section 4.5 (A1.23): taking the seventh smallest value as the median "moves T7 slightly toward its fail condition". Section 11 (A2.5): the effect on p of taking the form at whole-second times "has not been simulated". Blindness: "seen for the first 30 s of file a; blind otherwise". Section 6.2 notes: "Time since perturbation is tested three ways: T1 and T2 (light), T7 and T8 (Fenton), T10 (antioxidant)."
- **T8, not computable.** Section 4.5 (A1.21): b is not computable "if ȳ(200–400 s after peak) − B or peak − B is not positive in any of the 12 files, in which case no file is dropped". The test "is reported as neither passed nor failed" (A1.21; A3.2 (e)). The driver's reason is in part F. No other computation was attempted.
- **T9, four verdicts (A3.21: "Four verdicts, one for each of (i) to (iv); no joint verdict").**
  - (i) pass: L1, growth coupling, earns its place under the rule of Section 4.3. Section 6.2: "If (i) fails, the growth-coupling hypothesis does not transfer between runs"; it did not fail. Blindness: figure-level.
  - (ii) pass: ĉ_μ from the L1 fit on run a exceeds 0.8. Section 7: c_μ is identified "for 1 − c_μ as the ratio of post-drop to pre-drop net level, if the store is negligible (T10)"; "It trades against any error in F." Blindness: figure-level.
  - (iii) pass: L2, oxygen, does not earn its place. Section 6.2: "**(iii) has low power**: it can fail only if β is about 1 or more (Section 4.3), so a pass says little." Section 4.3: "A verdict 'L2 does not earn its place' therefore means 'β is below about 1', not 'oxygen has no effect'", and that reading "still rests on the spec-coder's study alone". Section 10: the specification "does not claim that oxygen modulates emission in these runs". Blindness: blind. The held-out scores that decide (iii) come from the L2 fit on run a noted in part F.
  - (iv) pass: β̂ from the L2 fit on run a lies in [0, 2]. Section 7: β is constrained "only if about 1 or more". Blindness: blind. β̂ comes from the same L2 fit on run a noted in part F.
  - Section 4.3 on the rule: "there are two held-out runs. The rule can show that a rung fails to transfer; it cannot give a significance level." The ladders calibrated on run b and on run c, and the in-sample falls on the calibration run, are "reported but not decisive" (Section 4.3). In the run-b ladder L2 is marked as earning its place; under Section 4.3 that decides nothing.
- **T10, pass.** Registered statement: "Bound on a cell-side store … Predicted: no large store." Section 6.2: figure-level, "Fig. 4b suggests ρ of a few per cent, so a pass is expected. A light leak at injection would raise ρ, so it cannot produce a false pass." Section 7: for f_s and k_min, "T10 gives a bound, not an estimate."
- **T11, pass.** Registered statement: "No overshoot after a small antioxidant dose … Eq. 9 destroys intermediates, so E ≈ 0." The fail reading, not reached, was "scavenging alone is not enough; something accumulates or ascorbate acts as a pro-oxidant". Section 4.5: the treatment of skipped windows "can only raise E/D, which works against a pass of T11". Section 6.2 notes: "Antioxidant dose scaling. Not testable", and "Eq. 9 alone is already contradicted by numbers seen"; "T10 and T11 test other consequences." A1.22: the run does not fit Section 4.4. Blindness: figure-level, "the outcome is open".
- **T12, pass.** Registered statement: "Restoring the growth-limiting resource restores emission." The ratio is at least 1.5 for both t_g = 16 h and t_g = 17 h. Section 6.2 had registered that "**a fail or an inconclusive result is likely**" (see part D), with the caveat that "the supplement says the measurement was interrupted several times for cell counts and the file shows no gaps, so its time axis may be spliced". Section 7: the identity of the limiting resource is not constrained; "T12 tests glucose re-supply in a different vessel, with an unmarked addition time." Section 10: no claim "that glucose is the resource whose exhaustion causes the drop".
- **T13, pass.** Registered statement: "One floor for all bioreactor files." The mean of the last hour of each of the five files is at least 0.9·F, compared as products (A3.17). Blindness: "seen: last-hour levels are 94–131 cps against about 91 cps at the end of S2".

## D. Consistency with prior exposure

Quantities that the output shows and that Section A or Section 6.1 listed before the run:

| Quantity | Section A / 6.1 | Output | Agree? |
|---|---|---|---|
| Time of the drop, runs a, b, c (Section A: "time of the steepest 5-min drop per run") | 12.92, 13.25, 13.33 h | t_d,a = 12.916666666666666 h; t_d,b = 13.25 h; t_d,c = 13.333333333333334 h (T5) | yes, at the two decimals of Section A |
| Last-hour levels, runs a, b, c and the 0.1 mM and 1 mM ascorbate files | 116, 125, 131 cps; 112 and 94 cps | 115.50555555555556, 125.48055555555555, 130.6575, 111.67666666666666, 94.40872464573492 cps (T13) | yes, at the whole-cps precision of Section A |
| Start of the injection gap, 0.1 mM file | zero-count block at 12.11–12.16 h | t_inj = 12.112777777777778 h (T11) | yes |
| 1 h bins scored per run, a, b, c (Section A, from the structural table) | 22, 18, 16 | band of Section 2.4 in `run.stdout`: 22, 18 and 16 bins (centres 1.5–22.5, 1.5–18.5, 1.5–16.5 h) | yes |
| 1 h bins of S2 (structural table) | 16 kept | "chi2 = 0.2077 on 16 bins of 1 h" | yes |

Expectations registered in Section 6.2 from prior exposure, against the outcomes:

| Test | Registered expectation | Outcome | Agree? |
|---|---|---|---|
| T5 | "a fail is expected"; the theorist's reading of Fig. 4a "gives roughly 0.3 h⁻¹ × 13 h / 5.48 ≈ 0.7" | fail; Λ_a = 0.11986565778598078, Λ_b = 0.15496630167614714, Λ_c = 0.5237171796751996 | the verdict agrees; the values of Λ are all below the rough figure-level reading of about 0.7 |
| T7 | file "a": decay "visibly not a single exponential" (Section A) | exponential chi2/dof_a = 43.09865441491041 | yes |
| T10 | "Fig. 4b suggests ρ of a few per cent, so a pass is expected" | pass; rho = 0.03870083060329349 | yes |
| T12 | "a fail or an inconclusive result is likely" (after the S3 scan of Section A found no step above about 17 cps on a base near 45 cps) | pass; ratio 1.8860929019524915 (t_g = 16 h) and 2.2982347291749887 (t_g = 17 h) | **no: the registered expectation was a fail or inconclusive; the outcome is a pass** |

Not the same quantity, so not compared: the end-of-S2 level of "about 91 cps" (Section A window mean over 3×10⁴–6.3×10⁴ s; quoted in T13) and the floor F = 76.87929073052632 cps fitted on S2; the floor of 100 cps assumed in the antioxidant note of Section 6.2 and the fitted F. The output does not show the Fenton jump indices (s = 29–155, Section 6.1), the peak-bin positions (s = 30–82 and 165, Section A), the pre-injection means (63–797 cps), the S2 window means, the peak 5-min means of runs a and b, the start level of run c, or the before/after means of the ascorbate files, t_inj of the 1 mM file (Section A: zero-count block at 12.00–12.08 h; the T10 row prints rho only), or pO₂ at the drop (91.8, 39.8, 64.7, Section A), so no comparison with those is possible.

## E. Limits

- One dataset, from one laboratory ([Vahalova2021]), with three bioreactor runs, one run per ascorbate dose, one S2 file, one S3 file and twelve Fenton files.
- The simulator is a hypothesis and not evidence. A pass does not establish the model; a fail does not establish an alternative. No outcome here is read as confirming or refuting a mechanism.
- Section 10: the specification does not claim that the model is correct or that any coefficient has a mechanistic meaning beyond its definition; the specification itself "reports no fit, no estimate and no result. Every number in Section 6 is a threshold chosen in advance, and Section A lists what was already known when it was chosen. Several tests are not blind; one (T5) is expected to fail and one (T12) is likely to" (this directory does not change the specification); it makes no claim about absolute photon yields, emitter identity or spectra; does not claim that a broad distribution of barriers exists in the medium or in cells ("The dataset cannot separate it from two discrete stores."); does not claim that glucose is the resource whose exhaustion causes the drop; does not claim that oxygen modulates emission in these runs or that the probe reading is an independent input; does not claim that any coefficient transfers to other cell types; makes no claim about signalling, coherence or diagnostic use; and the extension of Section 8 is not supported by any emission data.
- Tests that are not blind (Section 6.2, Blindness column): T1 seen (window means); T3 figure-level; T4 figure-level for the mean curve; T5 figure-level; T7 seen for the first 30 s of file a; T9 (i) and (ii) figure-level; T10 figure-level; T11 figure-level; T12 informed by the paper's report and the spec-coder's scan of S3; T13 seen. Blind: T2, T6 (as to q), T8, T9 (iii) and (iv), T4 per run.
- Low power: T9 (iii) "can fail only if β is about 1 or more … so a pass says little" (Section 6.2). The ladder rule works with two held-out runs and "cannot give a significance level" (Section 4.3).
- Judgement calls recorded in the amendments, among them: A1.12 (the S2 calibration on 1 h bins from 1 h at s = 0.05 supplies F, T_e and t₀; the alternative recorded is fit (ii) of T1, and "the direction of the effect on the tests that use F is not known"); A1.3 (common time origin of probe and photon files, labelled an unsupported assumption); A1.6 and A2.4 (the oxygen reading: A1.6 for the reference, the mean of the raw samples with 1 h ≤ t ≤ 2 h; A2.4, which replaced A1.6's interpolation at bin centres, for o_r at the centre of every surviving second by linear interpolation of the raw samples); A1.21 and A3.2 (how a statistic that cannot be evaluated is carried into a verdict); the readings of A1.23 and Amendment 3 that are decided by R3 or by the merged code (R2). Open points of Section 11 include: the effect of an error in the S2 calibration on the rung outcomes has not been simulated (A1.12); the recovery check has not been run in the repository under the rule of Section 5.5 (A2.10); the definition behind the spike counts of the first text is not known (A1.14); the effect on p in T7 of whole-second times has not been simulated (A2.5).
- Amendment 3 wrote the driver's readings into the specification before this run, from the list in PR #8, its independent review and the code. That search for unrecorded readings of the specification cannot be shown to be exhaustive: a choice in the code that touches a statistic and that no one noticed would not be in the amendment log.

## F. Anything unexpected in the run

- Errors: none. Exit status 0; standard error empty; no panic.
- Warnings: none printed.
- Voided fits and control breaches: "0 voided fits, 0 checked points with no q, largest q 0.0000. Every fit searched with exact bin values (Eq. 10)."
- Not computable: **T8**, with the driver's reason "b: file d: ȳ(200-400 s) − B = -212.1328 is not positive". Under A1.21 and Section 4.5 no file is dropped and T8 is neither passed nor failed. It was not computed any other way.
- Observation, not diagnosed: in the ladders calibrated on run a and on run c, the L2 fit on the calibration run has a higher χ² than the L1 fit it is added to (run a: 44.8408 against 31.9972, fall -12.8435; run c: 47.1562 against 35.3104, fall -11.8459), although L2 reduces to L1 at its null value β = 0 (Section 4.1). Both T9 (iii) and T9 (iv) rest on this run-a L2 fit: the β̂ of T9 (iv), 0.316063538601808, is its β, and the held-out scores that decide T9 (iii), 31.2429 and 108.1630, are those of its shape. No re-run or other fit was made to look into this.
- Observation: T12 passed where Section 6.2 registered that a fail or an inconclusive result was likely (part D).
