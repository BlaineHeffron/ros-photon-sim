# Report of the synthetic exclusion study

This report gives the outcome of the synthetic study planned in [PLAN.md](PLAN.md): every prediction of plan §9 and of Changes 3 and 4 beside its outcome, and the record of how the run was made (Changes 6 to 8). It draws on [out/TABLES.md](out/TABLES.md), made once by `study tab`.

What this is and is not:
- Every series here is synthetic, made by the generator of plan §2. No real file was read for this study.
- The generator is a hypothesis, not evidence. Its constants carry the labels of plan §2 and §3 and of Changes 3 and 4. The settings of the search (Changes 3, 4) were chosen post hoc, after the record was read and after the probe pass of the 13 first settings was seen.
- The outcome says what the rules do on the simulator's arms. It says nothing about any measurement, and no fitted value here is an estimate of an effect.

## 1. Outcome

Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).

| Rule | Cut | Demoted | Why (out/TABLES.md part 5) |
|---|---|---|---|
| A-1 | 1.406654293807824 | yes | false-negative rate 0.867 in D1-b and 0.863 in D3-b |
| B-1 | 0.352129449558022 | yes | false-negative rate above 0.20 in all 20 designated arms (0.653 to 0.823) |
| G-1 | 0.3119651051998407 | yes | false-negative rate above 0.20 in all 23 designated arms (0.847 to 0.953) |
| G-2 | 0.31359825941422603 | yes | false-negative rate above 0.20 in all 20 designated arms (0.637 to 0.833) |
| C-1 | 9 steps | yes | false-negative rate 0.653, 0.650, 0.747 and 0.783 in D1-0, D1-b, D3-0 and D3-b |
| C-2 | 9 steps | yes | false-positive rate 0.217 to 0.330 in the four D arms; false-negative rate above 0.20 in 29 U arms |
| D-1 | 0 | no | see below |

No rule is demoted for fireability; each of the six is demoted by its rates.

**D-1, as it is.** Its 15-of-300 value is −0.0069980423222649624, and the plan takes max(0, ·), so the cut is 0. At that cut no null arm is at 15 of 300: the null arms (the 17 arms Q) fire in 0 to 11 of 300, the largest being Q28 at 11 (0.037). The 43 designated arms fire in 243 to 272 of 300 (0.81 to 0.91), so the largest false-negative rate is 0.190 (U16-b, 57 of 300 not firing), against the 0.20 of the demotion rule, which is "applied as observed, with no allowance for sampling error" (plan §7.5). D-1 is not demoted.

So one rule survives. Spec Section 7.1: "The run is made if at least one rule survives the study, that is, is not demoted (Section 5)." The run on the real files is not part of this report.

The acceptance of the rerun holds: for all 60 arms of the test pass, replicates 0 to 9 made again by another session are identical byte for byte to those joined (out/rerun/compare.txt: 60 "identical", no DIFFER).

## 2. Admissibility

### 2.1 Plan §9.1, the 13 first settings

Outcome from admit.md of the first stop (Change 3; its 13 rows came out byte for byte again in the search and on J):

| Setting | Predicted probe-admissible | Outcome |
|---|---|---|
| U1, U2, U3, U4, U5, U7 | yes | no (U1 to U4 fail K_a and σ_lin_a; U5 and U7 also K_c) |
| U6 | no | no |
| D1, D3 | yes | yes |
| D2 | yes | no (W_b: 2 of 300 at or above m; σ_lin_a: 5 at or below m) |
| D4 | yes, low confidence | no (W_b 5, K_a 3, K_b 14, K_c 7, σ_lin_a 5, each short of 15 on one side) |
| M1, M2 | yes | no (σ_lin_a: 7 and 6 of 300 at or below m) |

Predicted admissible arms: U1 to U5, U7, D1 to D4, M1, M2, each with 0 and β (24 arms), and Q1 to Q5, Q7. Outcome: D1-0, D1-b, D3-0, D3-b, and no arm Q. The stop of plan §1 step 4 applied (Change 3). Predicted check medians for U7 (about 20, 21, 76 and 27, 27, 86): U7 is not in the test pass.

Check of Section 6.1, predicted medians (a; b; c): every 0 arm 24, 22, 80; every β arm 30, 28, 90. Outcome over the 46 arms of the base pass: 0 arms 22.9 to 25.7, 33.3 to 36.9, 76.8 to 82.3; β arms 28.2 to 59.6, 38.3 to 58.1, 82.4 to 104.4.

### 2.2 Change 3, the search

- **The grid.** Change 4 sets the 18 U grid points and the six M settings beside the verdicts of Change 3: of 13 "yes", 12 admissible (U18 not: K_c 14 of 300, predicted 26); both "coin flip" (U11, U13) admissible; none of the three "no" (U8, U10, U12). M3 (no) and M4 (coin flip) not admissible; M5 to M8 (yes) admissible. The counterparts U26, U27, U28, predicted as U9, all admissible.
- **Probabilities.** At least one U grid point admissible, about 0.7: 14 grid points and the three counterparts are. At least one M setting, about 0.9: four are.
- **Rules, if U settings are admissible:** A-1, C-1, C-2 and D-1 survive; B-1, G-1 and G-2 are demoted. Outcome: D-1 survives; the other six are demoted.
- **The U·β and M·β arms at Γ_a ≥ 0.20 fail the check on run b; at Γ_a 0.11 a coin flip.** Outcome: see 2.3.
- **Rules, if only M settings are admissible:** does not apply.

### 2.3 Change 4, the check of Section 6.1

| Prediction (low confidence) | Outcome (out/check.md) |
|---|---|
| Every 0 arm passes, medians about 25, 35, 79 | all 23 pass; medians 22.9 to 25.7, 33.3 to 36.9, 76.8 to 82.3 |
| β arms of U at Γ_a 0.20 and 0.316 fail on run b | at 0.20 (U14 to U17, U19) all pass; at 0.316 (U20 to U25) U23-b and U24-b fail on run b, U20-b, U21-b, U22-b and U25-b pass |
| β arms at Γ_a 0.11 (U9, U11, U13, U26, U27, U28) a coin flip, on run b | all six pass |
| β arms of M5 to M8 fail on run b | M8-b fails on run b; M5-b, M6-b and M7-b pass |

Three arms fail, each on the median χ² of run b alone: U23-b 58.07, U24-b 57.66, M8-b 56.06, against the bound 55.0326. The stop point of plan §1 step 4 was passed: D 4 of 4 arms admissible, U 32 of 34, M 7 of 8. The test pass has 60 arms: the 43 admissible arms, and Q9, Q11, Q13 to Q17 and Q19 to Q28.

| Arm | Replicates | median χ²_a | median χ²_b | median χ²_c | Admissible |
|---|---|---|---|---|---|
| D1-0 | 300 | 24.82 | 35.13 | 78.76 | yes |
| D1-b | 300 | 28.19 | 53.93 | 82.37 | yes |
| D3-0 | 300 | 25.26 | 35.60 | 78.54 | yes |
| D3-b | 300 | 31.22 | 51.51 | 85.81 | yes |
| U9-0 | 298 | 22.90 | 34.62 | 78.58 | yes |
| U9-b | 298 | 31.93 | 39.89 | 91.39 | yes |
| U11-0 | 299 | 23.55 | 35.90 | 78.85 | yes |
| U11-b | 299 | 32.55 | 44.35 | 89.16 | yes |
| U13-0 | 298 | 23.80 | 34.32 | 79.58 | yes |
| U13-b | 298 | 33.89 | 48.22 | 87.77 | yes |
| U14-0 | 296 | 24.84 | 36.15 | 81.32 | yes |
| U14-b | 296 | 39.74 | 42.36 | 95.11 | yes |
| U15-0 | 300 | 23.55 | 35.57 | 78.02 | yes |
| U15-b | 300 | 35.89 | 41.55 | 91.53 | yes |
| U16-0 | 299 | 23.57 | 34.13 | 78.73 | yes |
| U16-b | 299 | 38.24 | 42.26 | 93.25 | yes |
| U17-0 | 299 | 23.71 | 34.97 | 81.29 | yes |
| U17-b | 299 | 39.07 | 41.89 | 94.90 | yes |
| U19-0 | 298 | 24.27 | 36.91 | 80.54 | yes |
| U19-b | 298 | 43.11 | 45.54 | 93.45 | yes |
| U20-0 | 298 | 25.66 | 35.65 | 79.37 | yes |
| U20-b | 298 | 57.79 | 53.33 | 100.24 | yes |
| U21-0 | 299 | 23.74 | 33.56 | 81.28 | yes |
| U21-b | 299 | 55.81 | 52.89 | 104.39 | yes |
| U22-0 | 298 | 23.18 | 34.97 | 76.78 | yes |
| U22-b | 298 | 55.13 | 55.01 | 101.16 | yes |
| U23-0 | 298 | 25.00 | 34.60 | 81.25 | yes |
| U23-b | 298 | 59.61 | 58.07 | 100.74 | no |
| U24-0 | 299 | 25.05 | 33.60 | 78.17 | yes |
| U24-b | 299 | 57.63 | 57.66 | 104.21 | no |
| U25-0 | 298 | 23.91 | 36.25 | 79.98 | yes |
| U25-b | 298 | 59.14 | 54.82 | 102.00 | yes |
| M5-0 | 299 | 23.68 | 33.79 | 82.26 | yes |
| M5-b | 299 | 37.05 | 50.15 | 88.29 | yes |
| M6-0 | 299 | 23.44 | 34.60 | 77.27 | yes |
| M6-b | 299 | 38.79 | 53.16 | 87.88 | yes |
| M7-0 | 299 | 24.15 | 35.24 | 78.81 | yes |
| M7-b | 299 | 38.68 | 53.96 | 95.30 | yes |
| M8-0 | 299 | 23.61 | 33.96 | 79.27 | yes |
| M8-b | 299 | 36.76 | 56.06 | 92.80 | no |
| U26-0 | 297 | 24.56 | 33.28 | 78.07 | yes |
| U26-b | 297 | 32.97 | 38.31 | 89.49 | yes |
| U27-0 | 298 | 23.65 | 35.65 | 77.16 | yes |
| U27-b | 298 | 32.21 | 38.85 | 93.28 | yes |
| U28-0 | 298 | 23.45 | 35.34 | 80.94 | yes |
| U28-b | 299 | 32.88 | 39.63 | 90.13 | yes |

"Replicates" is the number of replicates whose three L1 fits converged, on which the medians rest; every base file has 300 rows.

### 2.4 What the report says of kind U and kind M (Changes 3 and 4)

- These settings were fitted to the three probe statistics of the real probes.
- E5 is nine separate conditions. A wide draw of v passes it because some replicates are deep in run a and others shallow in run c; the measured values of run a and run c pull the early course in opposite directions under one set of constants, so the three real probes are not typical of one replicate.
- For every admissible U and M setting and each run, the replicates at or beyond the measured value in both K_r and σ_lin,r, all four cells (Change 5 item 2; out/TABLES.md part 6). A description; it decides nothing.

From the probe files: the replicates with K_r at or below (≤) or at or above (≥) its measured value, crossed with σ_lin,r likewise, each side counted as E5 counts it. A description; it decides nothing.

| Setting | Run | K ≤, σ_lin ≤ | K ≤, σ_lin ≥ | K ≥, σ_lin ≤ | K ≥, σ_lin ≥ |
|---|---|---|---|---|---|
| U9 | a | 0 | 23 | 36 | 241 |
| U9 | b | 13 | 166 | 110 | 11 |
| U9 | c | 0 | 57 | 111 | 132 |
| U11 | a | 0 | 16 | 68 | 216 |
| U11 | b | 4 | 143 | 133 | 20 |
| U11 | c | 0 | 53 | 161 | 86 |
| U13 | a | 0 | 15 | 99 | 186 |
| U13 | b | 1 | 117 | 162 | 20 |
| U13 | c | 0 | 41 | 146 | 113 |
| U14 | a | 0 | 36 | 24 | 240 |
| U14 | b | 4 | 158 | 117 | 21 |
| U14 | c | 0 | 37 | 127 | 136 |
| U15 | a | 0 | 57 | 30 | 213 |
| U15 | b | 4 | 172 | 105 | 19 |
| U15 | c | 0 | 51 | 117 | 132 |
| U16 | a | 0 | 27 | 50 | 223 |
| U16 | b | 4 | 136 | 138 | 22 |
| U16 | c | 0 | 24 | 116 | 160 |
| U17 | a | 0 | 48 | 69 | 183 |
| U17 | b | 6 | 153 | 124 | 17 |
| U17 | c | 0 | 41 | 149 | 110 |
| U19 | a | 0 | 32 | 96 | 172 |
| U19 | b | 3 | 124 | 155 | 18 |
| U19 | c | 0 | 50 | 142 | 108 |
| U20 | a | 0 | 112 | 56 | 132 |
| U20 | b | 10 | 162 | 101 | 27 |
| U20 | c | 2 | 30 | 114 | 154 |
| U21 | a | 0 | 112 | 80 | 108 |
| U21 | b | 4 | 172 | 110 | 14 |
| U21 | c | 0 | 52 | 115 | 133 |
| U22 | a | 0 | 92 | 105 | 103 |
| U22 | b | 7 | 138 | 138 | 17 |
| U22 | c | 0 | 26 | 147 | 127 |
| U23 | a | 0 | 104 | 96 | 100 |
| U23 | b | 7 | 143 | 132 | 18 |
| U23 | c | 0 | 42 | 150 | 108 |
| U24 | a | 0 | 71 | 133 | 96 |
| U24 | b | 5 | 107 | 173 | 15 |
| U24 | c | 0 | 15 | 153 | 132 |
| U25 | a | 0 | 76 | 159 | 65 |
| U25 | b | 4 | 120 | 163 | 13 |
| U25 | c | 0 | 40 | 170 | 90 |
| M5 | a | 3 | 80 | 20 | 197 |
| M5 | b | 8 | 92 | 68 | 132 |
| M5 | c | 7 | 64 | 53 | 176 |
| M6 | a | 2 | 78 | 30 | 190 |
| M6 | b | 7 | 96 | 71 | 126 |
| M6 | c | 8 | 69 | 70 | 153 |
| M7 | a | 2 | 89 | 43 | 166 |
| M7 | b | 28 | 95 | 75 | 102 |
| M7 | c | 9 | 65 | 83 | 143 |
| M8 | a | 7 | 90 | 56 | 147 |
| M8 | b | 19 | 91 | 77 | 113 |
| M8 | c | 17 | 55 | 83 | 145 |
| U26 | a | 0 | 26 | 33 | 241 |
| U26 | b | 7 | 152 | 117 | 24 |
| U26 | c | 0 | 55 | 124 | 121 |
| U27 | a | 0 | 20 | 50 | 230 |
| U27 | b | 10 | 155 | 115 | 20 |
| U27 | c | 0 | 70 | 115 | 115 |
| U28 | a | 0 | 29 | 34 | 237 |
| U28 | b | 5 | 162 | 106 | 27 |
| U28 | c | 0 | 63 | 119 | 118 |

## 3. Fireability

Predicted (plan §9.2, repeated by Change 4), in every admissible null arm: A-1 about 270; B-1, G-1 and G-2 about 297; C-1 and C-2 300; D-1 about 298. No rule demoted for fireability.

Outcome (out/TABLES.md part 2), the range over the admissible null arms of each rule: A-1 254 to 289; B-1 296 to 300; G-1 296 to 300; G-2 296 to 300; C-1 and C-2 300; D-1 222 to 259 (its null arms are the 17 arms Q). No rule is demoted for fireability.

In the designated arms (plan §7.2, "also per designated arm, for the report"): A-1 256 (D1-b) and 246 (D3-b); B-1, G-1, G-2 and D-1 296 to 300; C-1 and C-2 300. A-1 in the 0 and β arms that are neither null nor designated for it: down to 212 (U25-b).

In the arms Q, which are null arms of D-1 only, the replicates that can fire are, as plan §7.2 asks them reported: A-1 0 to 7, B-1, G-1 and G-2 0 to 183, C-1 and C-2 300. They decide nothing there.

Fits not converged (plan §9.2 predicted them rare: about 1 % per P-A L2 fit and fewer for the others). out/TABLES.md part 6 gives counts per arm and fit kind: open S2 0 to 4 per arm; open P-A 10 to 125 in the 0 and β arms and 1326 to 1706 in the arms Q; open base fits 0 to 2 in the 0 and β arms and 143 to 365 in the arms Q; open window fits 22 to 67 in the 0 and β arms and 0 in the arms Q.

## 4. Cuts

Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).

| Rule | Plan §9.3 | Change 4 (arm predicted to set it) | Outcome: 15-of-300 value | Outcome: cut | Observed: null arms at 15 of 300 |
|---|---|---|---|---|---|
| A-1 | 5 (U1-0) | 5 (U25-0) | 1.406654293807824 | 1.406654293807824 | U17-0 |
| B-1 | 0.5 (U5-0) | 0.5 (U9-0) | 0.352129449558022 | 0.352129449558022 | U28-0 |
| G-1 | 0.2 (M1-β) | 0.2 (D1-β); Change 5 item 1: "the cut comes out somewhat below 0.2, where D1-β fires in 0.05 by construction; a U·β arm at Γ_a 0.11 that passes the check may set it instead" | 0.3119651051998407 | 0.3119651051998407 | U9-b and U15-b; D1-b fires 0.003 |
| G-2 | 0.6 (U1-0) | 0.6 (U9-0) | 0.31359825941422603 | 0.31359825941422603 | D3-0, U9-0 and U28-0 |
| C-1 | 3 (U4-0) | 4 (M8-0) | 9 | 9 | none; the largest at the cut is 11 (U13-b), the cut being a whole number |
| C-2 | 3 | 4 | (takes c_C) | 9 | (C-2 takes c_C) |
| D-1 | 0.01 (Q2) | 0.01 (Q26) | −0.0069980423222649624 | 0 (max(0, ·)) | none; the largest at the cut is 11 (Q28) |

## 5. Rates at the cut, arm by arm

### 5.1 Change 4, arm by arm

Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).

Each cell is the prediction of Change 4 (at its predicted cuts), then the outcome at the cuts above: the fraction of 300 replicates that fire. n marks a null arm, whose rate is the false-positive rate; d a designated arm, whose false-negative rate is 1 minus the rate. Counts, standard errors and the bound at 0 of 300 are in out/TABLES.md part 4. The three arms that failed the check were not run.

| Arm | A-1 | B-1 | G-1 | G-2 | C-1 | C-2 | D-1 |
|---|---|---|---|---|---|---|---|
| D1-0 | 0.02 → 0.010 n | 0.03 → 0.023 n | 0.40 → 0.083 d | 0.03 → 0.030 n | 0.93 → 0.347 d | 0.01 → 0.217 n | 1.00 → 0.890 d |
| D1-b | 0.95 → 0.133 d | 0.40 → 0.270 d | 0.03 → 0.003 n | 0.20 → 0.300 d | 0.93 → 0.350 d | 0.01 → 0.240 n | 1.00 → 0.847 d |
| D3-0 | 0.02 → 0.037 n | 0.03 → 0.030 n | 0.40 → 0.060 d | 0.03 → 0.050 n | 0.85 → 0.253 d | 0.02 → 0.330 n | 1.00 → 0.817 d |
| D3-b | 0.92 → 0.137 d | 0.40 → 0.267 d | 0.03 → 0.020 n | 0.20 → 0.323 d | 0.85 → 0.217 d | 0.02 → 0.330 n | 1.00 → 0.843 d |
| U9-0 | 0.03 → 0.013 n | 0.05 → 0.030 n | 0.40 → 0.137 d | 0.05 → 0.050 n | 0.00 → 0.023 n | 0.99 → 0.703 d | 1.00 → 0.903 d |
| U9-b | 0.40 → 0.137 | 0.50 → 0.307 d | 0.04 → 0.050 n | 0.24 → 0.360 d | 0.00 → 0.013 n | 0.99 → 0.737 d | 1.00 → 0.867 d |
| U11-0 | 0.03 → 0.017 n | 0.04 → 0.033 n | 0.40 → 0.137 d | 0.03 → 0.040 n | 0.00 → 0.013 n | 0.99 → 0.737 d | 1.00 → 0.837 d |
| U11-b | 0.45 → 0.173 | 0.51 → 0.323 d | 0.04 → 0.037 n | 0.27 → 0.353 d | 0.00 → 0.020 n | 0.99 → 0.760 d | 1.00 → 0.837 d |
| U13-0 | 0.03 → 0.027 n | 0.04 → 0.030 n | 0.40 → 0.103 d | 0.03 → 0.043 n | 0.00 → 0.017 n | 0.99 → 0.733 d | 1.00 → 0.860 d |
| U13-b | 0.50 → 0.187 | 0.52 → 0.277 d | 0.04 → 0.023 n | 0.30 → 0.333 d | 0.00 → 0.037 n | 0.99 → 0.733 d | 1.00 → 0.833 d |
| U14-0 | 0.03 → 0.030 n | 0.04 → 0.037 n | 0.40 → 0.133 d | 0.03 → 0.043 n | 0.00 → 0.020 n | 0.99 → 0.727 d | 1.00 → 0.873 d |
| U14-b | 0.40 → 0.117 | 0.51 → 0.283 d | 0.04 → 0.013 n | 0.24 → 0.277 d | 0.00 → 0.020 n | 0.99 → 0.737 d | 1.00 → 0.850 d |
| U15-0 | 0.03 → 0.043 n | 0.04 → 0.027 n | 0.40 → 0.143 d | 0.03 → 0.043 n | 0.00 → 0.007 n | 0.99 → 0.823 d | 1.00 → 0.873 d |
| U15-b | 0.40 → 0.150 | 0.51 → 0.263 d | 0.04 → 0.050 n | 0.24 → 0.300 d | 0.00 → 0.003 n | 0.99 → 0.817 d | 1.00 → 0.880 d |
| U16-0 | 0.03 → 0.017 n | 0.04 → 0.030 n | 0.40 → 0.113 d | 0.03 → 0.017 n | 0.00 → 0.023 n | 0.99 → 0.710 d | 1.00 → 0.830 d |
| U16-b | 0.45 → 0.127 | 0.52 → 0.303 d | 0.04 → 0.023 n | 0.27 → 0.333 d | 0.00 → 0.013 n | 0.99 → 0.753 d | 1.00 → 0.810 d |
| U17-0 | 0.03 → 0.050 n | 0.04 → 0.027 n | 0.40 → 0.120 d | 0.03 → 0.033 n | 0.00 → 0.017 n | 0.99 → 0.797 d | 1.00 → 0.867 d |
| U17-b | 0.45 → 0.160 | 0.52 → 0.250 d | 0.04 → 0.033 n | 0.27 → 0.313 d | 0.00 → 0.010 n | 0.99 → 0.787 d | 1.00 → 0.853 d |
| U19-0 | 0.03 → 0.027 n | 0.04 → 0.017 n | 0.40 → 0.070 d | 0.03 → 0.020 n | 0.00 → 0.020 n | 0.99 → 0.720 d | 1.00 → 0.837 d |
| U19-b | 0.50 → 0.160 | 0.53 → 0.297 d | 0.04 → 0.037 n | 0.30 → 0.317 d | 0.00 → 0.013 n | 0.99 → 0.750 d | 1.00 → 0.817 d |
| U20-0 | 0.03 → 0.027 n | 0.04 → 0.027 n | 0.40 → 0.110 d | 0.03 → 0.027 n | 0.00 → 0.010 n | 0.99 → 0.777 d | 1.00 → 0.880 d |
| U20-b | 0.40 → 0.110 | 0.52 → 0.197 d | 0.04 → 0.033 n | 0.24 → 0.167 d | 0.00 → 0.017 n | 0.99 → 0.790 d | 1.00 → 0.857 d |
| U21-0 | 0.03 → 0.037 n | 0.04 → 0.027 n | 0.40 → 0.100 d | 0.03 → 0.033 n | 0.00 → 0.007 n | 0.99 → 0.767 d | 1.00 → 0.840 d |
| U21-b | 0.40 → 0.113 | 0.52 → 0.177 d | 0.04 → 0.037 n | 0.24 → 0.167 d | 0.00 → 0.003 n | 0.99 → 0.783 d | 1.00 → 0.843 d |
| U22-0 | 0.03 → 0.013 n | 0.04 → 0.013 n | 0.40 → 0.073 d | 0.03 → 0.020 n | 0.00 → 0.007 n | 0.99 → 0.760 d | 1.00 → 0.873 d |
| U22-b | 0.45 → 0.160 | 0.53 → 0.233 d | 0.04 → 0.033 n | 0.27 → 0.223 d | 0.00 → 0.003 n | 0.99 → 0.773 d | 1.00 → 0.890 d |
| U23-0 | 0.03 → 0.033 n | 0.04 → 0.023 n | 0.40 → 0.097 d | 0.03 → 0.023 n | 0.00 → 0.010 n | 0.99 → 0.770 d | 1.00 → 0.850 d |
| U24-0 | 0.03 → 0.017 n | 0.04 → 0.010 n | 0.40 → 0.053 d | 0.03 → 0.020 n | 0.00 → 0.003 n | 0.99 → 0.730 d | 1.00 → 0.890 d |
| U25-0 | 0.05 → 0.013 n | 0.04 → 0.017 n | 0.40 → 0.047 d | 0.03 → 0.020 n | 0.00 → 0.017 n | 0.99 → 0.747 d | 1.00 → 0.863 d |
| U25-b | 0.50 → 0.157 | 0.54 → 0.257 d | 0.04 → 0.013 n | 0.30 → 0.250 d | 0.00 → 0.000 n | 0.99 → 0.800 d | 1.00 → 0.877 d |
| M5-0 | 0.03 → 0.010 n | 0.04 → 0.030 n | 0.40 → 0.127 d | 0.03 → 0.033 n | 0.02 → 0.033 n | 0.85 → 0.683 | 1.00 → 0.847 d |
| M5-b | 0.70 → 0.110 | 0.50 → 0.233 d | 0.04 → 0.043 n | 0.22 → 0.227 d | 0.02 → 0.017 n | 0.85 → 0.720 | 1.00 → 0.860 d |
| M6-0 | 0.03 → 0.030 n | 0.04 → 0.033 n | 0.40 → 0.097 d | 0.03 → 0.047 n | 0.02 → 0.013 n | 0.85 → 0.773 | 1.00 → 0.877 d |
| M6-b | 0.70 → 0.133 | 0.50 → 0.253 d | 0.04 → 0.030 n | 0.22 → 0.280 d | 0.02 → 0.013 n | 0.85 → 0.743 | 1.00 → 0.870 d |
| M7-0 | 0.03 → 0.033 n | 0.04 → 0.027 n | 0.40 → 0.073 d | 0.03 → 0.043 n | 0.04 → 0.033 n | 0.75 → 0.700 | 1.00 → 0.830 d |
| M7-b | 0.80 → 0.167 | 0.50 → 0.220 d | 0.04 → 0.010 n | 0.22 → 0.283 d | 0.04 → 0.030 n | 0.75 → 0.760 | 1.00 → 0.873 d |
| M8-0 | 0.03 → 0.047 n | 0.04 → 0.020 n | 0.40 → 0.073 d | 0.03 → 0.037 n | 0.05 → 0.027 n | 0.75 → 0.697 | 1.00 → 0.867 d |
| U26-0 | 0.03 → 0.030 n | 0.04 → 0.017 n | 0.40 → 0.147 d | 0.03 → 0.017 n | 0.00 → 0.023 n | 1.00 → 0.680 d | 1.00 → 0.907 d |
| U26-b | 0.40 → 0.160 | 0.50 → 0.260 d | 0.04 → 0.040 n | 0.24 → 0.293 d | 0.00 → 0.023 n | 1.00 → 0.640 d | 1.00 → 0.870 d |
| U27-0 | 0.03 → 0.033 n | 0.04 → 0.033 n | 0.40 → 0.150 d | 0.03 → 0.030 n | 0.01 → 0.023 n | 0.97 → 0.687 d | 1.00 → 0.857 d |
| U27-b | 0.40 → 0.140 | 0.50 → 0.330 d | 0.04 → 0.033 n | 0.24 → 0.347 d | 0.01 → 0.017 n | 0.97 → 0.713 d | 1.00 → 0.840 d |
| U28-0 | 0.03 → 0.017 n | 0.04 → 0.050 n | 0.40 → 0.153 d | 0.03 → 0.050 n | 0.01 → 0.027 n | 0.88 → 0.697 d | 1.00 → 0.840 d |
| U28-b | 0.40 → 0.130 | 0.50 → 0.347 d | 0.04 → 0.020 n | 0.24 → 0.363 d | 0.00 → 0.013 n | 0.95 → 0.697 d | 1.00 → 0.827 d |
| Q9 | 0.50 → 0.000 | 0.70 → 0.303 | 0.02 → 0.007 | 0.40 → 0.350 | 0.00 → 0.217 | 0.99 → 0.317 | 0.04 → 0.027 n |
| Q11 | 0.50 → 0.010 | 0.70 → 0.287 | 0.02 → 0.000 | 0.40 → 0.313 | 0.00 → 0.217 | 0.99 → 0.323 | 0.04 → 0.023 n |
| Q13 | 0.50 → 0.010 | 0.70 → 0.243 | 0.02 → 0.000 | 0.40 → 0.287 | 0.00 → 0.223 | 0.99 → 0.320 | 0.04 → 0.027 n |
| Q14 | 0.50 → 0.020 | 0.70 → 0.080 | 0.02 → 0.007 | 0.40 → 0.147 | 0.00 → 0.253 | 0.99 → 0.290 | 0.04 → 0.013 n |
| Q15 | 0.50 → 0.010 | 0.70 → 0.157 | 0.02 → 0.017 | 0.40 → 0.170 | 0.00 → 0.227 | 0.99 → 0.300 | 0.04 → 0.033 n |
| Q16 | 0.50 → 0.007 | 0.70 → 0.087 | 0.02 → 0.000 | 0.40 → 0.127 | 0.00 → 0.207 | 0.99 → 0.340 | 0.04 → 0.013 n |
| Q17 | 0.50 → 0.003 | 0.70 → 0.103 | 0.02 → 0.003 | 0.40 → 0.120 | 0.00 → 0.220 | 0.99 → 0.320 | 0.04 → 0.017 n |
| Q19 | 0.50 → 0.007 | 0.70 → 0.103 | 0.02 → 0.003 | 0.40 → 0.107 | 0.00 → 0.217 | 0.99 → 0.357 | 0.04 → 0.030 n |
| Q20 | 0.50 → 0.010 | 0.70 → 0.007 | 0.02 → 0.000 | 0.40 → 0.007 | 0.00 → 0.237 | 0.99 → 0.360 | 0.04 → 0.013 n |
| Q21 | 0.50 → 0.003 | 0.70 → 0.000 | 0.02 → 0.000 | 0.40 → 0.000 | 0.00 → 0.260 | 0.99 → 0.347 | 0.04 → 0.020 n |
| Q22 | 0.50 → 0.003 | 0.70 → 0.003 | 0.02 → 0.000 | 0.40 → 0.007 | 0.00 → 0.193 | 0.99 → 0.317 | 0.04 → 0.010 n |
| Q23 | 0.50 → 0.000 | 0.70 → 0.003 | 0.02 → 0.000 | 0.40 → 0.003 | 0.00 → 0.230 | 0.99 → 0.333 | 0.04 → 0.020 n |
| Q24 | 0.50 → 0.003 | 0.70 → 0.000 | 0.02 → 0.000 | 0.40 → 0.003 | 0.00 → 0.243 | 0.99 → 0.353 | 0.04 → 0.013 n |
| Q25 | 0.50 → 0.000 | 0.70 → 0.007 | 0.02 → 0.000 | 0.40 → 0.007 | 0.00 → 0.253 | 0.99 → 0.300 | 0.04 → 0.027 n |
| Q26 | 0.50 → 0.020 | 0.70 → 0.320 | 0.02 → 0.003 | 0.40 → 0.463 | 0.00 → 0.317 | 1.00 → 0.240 | 0.05 → 0.033 n |
| Q27 | 0.50 → 0.007 | 0.70 → 0.240 | 0.02 → 0.007 | 0.40 → 0.297 | 0.00 → 0.120 | 0.96 → 0.480 | 0.02 → 0.000 n |
| Q28 | 0.50 → 0.013 | 0.70 → 0.300 | 0.02 → 0.003 | 0.40 → 0.403 | 0.00 → 0.197 | 0.97 → 0.410 | 0.04 → 0.037 n |
| U23-b | 0.45 → not run | 0.53 → not run | 0.04 → not run | 0.27 → not run | 0.00 → not run | 0.99 → not run | 1.00 → not run |
| U24-b | 0.50 → not run | 0.54 → not run | 0.04 → not run | 0.30 → not run | 0.00 → not run | 0.99 → not run | 1.00 → not run |
| M8-b | 0.80 → not run | 0.50 → not run | 0.04 → not run | 0.22 → not run | 0.05 → not run | 0.75 → not run | 1.00 → not run |

### 5.2 Plan §9.3

Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).

| Rule | Plan §9.3: cut; false-positive rate per null arm; false-negative rate per designated arm; demoted | Outcome |
|---|---|---|
| A-1 | c_A = 5; U1-0 0.05, U2-0 to U5-0 and U7-0 0.03, D1-0 to D4-0 0.02, M1-0 and M2-0 0.03; D1-β 0.05, D2-β 0.70, D3-β 0.08, D4-β 0.35; **yes**, by D2-β and D4-β | cut 1.4067; D1-0 fires 0.010, D3-0 0.037; D1-b fires 0.133 (false-negative 0.867), D3-b 0.137 (0.863); **yes**, by D1-b and D3-b. U1 to U7, D2, D4, M1, M2: not in the test pass |
| B-1 | c_B = 0.5; U5-0 0.05, other U·s-0 0.04, D·s-0 0.03, M·s-0 0.04; false-negative U·s-β 0.50 (U5-β 0.65), D·s-β 0.60, M·s-β 0.55; **yes** | cut 0.3521; D1-0 0.023, D3-0 0.030; D1-b fires 0.270 (false-negative 0.730), D3-b 0.267 (0.733); **yes**. Other arms named: not in the test pass |
| G-1 | c_G1 = 0.2; M1-β 0.05, other β arms 0.04 (D·s-β 0.03); every 0 arm fires 0.40; **yes** | cut 0.3120; D1-b 0.003, D3-b 0.020; D1-0 fires 0.083, D3-0 0.060; **yes**. Other arms named: not in the test pass |
| G-2 | c_G2 = 0.6; U1-0 0.05, other 0 arms 0.03; false-negative 0.80 in every β arm (U5-β 0.85), that is, fires 0.20 (U5-β 0.15); **yes** | cut 0.3136; D1-0 0.030, D3-0 0.050; D1-b fires 0.300 (false-negative 0.700), D3-b 0.323 (0.677); **yes**. Other arms named: not in the test pass |
| C-1 | c_C = 3 steps; U and M arms 0.00 to 0.03; D1 fires 0.96, D2 0.98, D3 0.90, D4 0.84 (0 and β alike); no | cut 9; D1-0 fires 0.347, D1-b 0.350, D3-0 0.253, D3-b 0.217; **yes**. U1 to U7, D2, D4, M1, M2: not in the test pass |
| C-2 | c_C = 3 steps; D1 0.003, D2 0.001, D3 0.01, D4 0.016; U4-0 fires 0.75, U4-β 0.88, U3 0.95, U1, U7 0.99, U2 1.00, U5 0.98; **yes**, by U4-0 | cut 9; D1-0 0.217, D1-b 0.240, D3-0 0.330, D3-b 0.330; **yes**, by the D arms and 29 U arms. U1 to U7, D2, D4: not in the test pass |
| D-1 | c_D = 0.01; Q2 0.05, Q1, Q4, Q5, Q7 0.04, Q3 0.02; 0.00 false-negative in every U, D and M arm; no | cut 0; D1-0 fires 0.890, D1-b 0.847, D3-0 0.817, D3-b 0.843; **no**. Q1 to Q7: not in the test pass |

### 5.3 Plan §9.4

Post hoc: the base truth and the SD of the floor error are fitted values of the runs whose outcome prompted the document (Section 6.1).

The four D arms were run; every other row is a setting that was not probe-admissible and so is not in the test pass.

| Arm | A-1 | B-1 | G-1 | G-2 | C-1 | C-2 | D-1 | Outcome |
|---|---|---|---|---|---|---|---|---|
| U1-0 | 0.05 | 0.04 | 0.40 | 0.05 | 0.00 | 0.99 | 1.00 | not in the test pass (setting not probe-admissible) |
| U1-β | 0.30 | 0.50 | 0.04 | 0.20 | 0.00 | 0.99 | 1.00 | not in the test pass (setting not probe-admissible) |
| U2-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.00 | 1.00 | 1.00 | not in the test pass (setting not probe-admissible) |
| U2-β | 0.30 | 0.50 | 0.04 | 0.20 | 0.00 | 1.00 | 1.00 | not in the test pass (setting not probe-admissible) |
| U3-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.01 | 0.95 | 1.00 | not in the test pass (setting not probe-admissible) |
| U3-β | 0.30 | 0.50 | 0.04 | 0.20 | 0.01 | 0.95 | 1.00 | not in the test pass (setting not probe-admissible) |
| U4-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.03 | 0.75 | 1.00 | not in the test pass (setting not probe-admissible) |
| U4-β | 0.30 | 0.50 | 0.04 | 0.20 | 0.01 | 0.88 | 1.00 | not in the test pass (setting not probe-admissible) |
| U5-0 | 0.03 | 0.05 | 0.40 | 0.03 | 0.00 | 0.98 | 1.00 | not in the test pass (setting not probe-admissible) |
| U5-β | 0.20 | 0.35 | 0.04 | 0.15 | 0.00 | 0.98 | 1.00 | not in the test pass (setting not probe-admissible) |
| U7-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.00 | 0.99 | 1.00 | not in the test pass (setting not probe-admissible) |
| U7-β | 0.30 | 0.50 | 0.04 | 0.20 | 0.00 | 0.99 | 1.00 | not in the test pass (setting not probe-admissible) |
| D1-0 | 0.02 → 0.010 n | 0.03 → 0.023 n | 0.40 → 0.083 d | 0.03 → 0.030 n | 0.96 → 0.347 d | 0.003 → 0.217 n | 1.00 → 0.890 d | run |
| D1-β | 0.95 → 0.133 d | 0.40 → 0.270 d | 0.03 → 0.003 n | 0.20 → 0.300 d | 0.96 → 0.350 d | 0.003 → 0.240 n | 1.00 → 0.847 d | run |
| D2-0 | 0.02 | 0.03 | 0.40 | 0.03 | 0.98 | 0.001 | 1.00 | not in the test pass (setting not probe-admissible) |
| D2-β | 0.30 | 0.40 | 0.03 | 0.20 | 0.98 | 0.001 | 1.00 | not in the test pass (setting not probe-admissible) |
| D3-0 | 0.02 → 0.037 n | 0.03 → 0.030 n | 0.40 → 0.060 d | 0.03 → 0.050 n | 0.90 → 0.253 d | 0.01 → 0.330 n | 1.00 → 0.817 d | run |
| D3-β | 0.92 → 0.137 d | 0.40 → 0.267 d | 0.03 → 0.020 n | 0.20 → 0.323 d | 0.90 → 0.217 d | 0.01 → 0.330 n | 1.00 → 0.843 d | run |
| D4-0 | 0.02 | 0.03 | 0.40 | 0.03 | 0.84 | 0.016 | 1.00 | not in the test pass (setting not probe-admissible) |
| D4-β | 0.65 | 0.40 | 0.03 | 0.20 | 0.84 | 0.016 | 1.00 | not in the test pass (setting not probe-admissible) |
| M1-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.00 | 0.95 | 1.00 | not in the test pass (setting not probe-admissible) |
| M1-β | 0.60 | 0.45 | 0.05 | 0.20 | 0.00 | 0.95 | 1.00 | not in the test pass (setting not probe-admissible) |
| M2-0 | 0.03 | 0.04 | 0.40 | 0.03 | 0.01 | 0.85 | 1.00 | not in the test pass (setting not probe-admissible) |
| M2-β | 0.60 | 0.45 | 0.04 | 0.20 | 0.01 | 0.85 | 1.00 | not in the test pass (setting not probe-admissible) |
| Q1 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 | not in the test pass (setting not probe-admissible) |
| Q2 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 1.00 | 0.05 | not in the test pass (setting not probe-admissible) |
| Q3 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.96 | 0.02 | not in the test pass (setting not probe-admissible) |
| Q4 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.97 | 0.04 | not in the test pass (setting not probe-admissible) |
| Q5 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.98 | 0.04 | not in the test pass (setting not probe-admissible) |
| Q7 | 0.50 | 0.70 | 0.02 | 0.40 | 0.00 | 0.99 | 0.04 | not in the test pass (setting not probe-admissible) |

## 6. Demotions

| | Demoted | Surviving |
|---|---|---|
| Plan §9.3 | A-1, B-1, G-1, G-2, C-2 | C-1, D-1 |
| Change 3 (if U settings are admissible) | B-1, G-1, G-2 | A-1, C-1, C-2, D-1 |
| Change 4 | B-1, G-1, G-2 | A-1, C-1, C-2, D-1 |
| Outcome | A-1, B-1, G-1, G-2, C-1, C-2 | D-1 |

## 7. Reported, deciding nothing

- **The columns that the base and test passes share** are equal in all 43 arms of both (out/TABLES.md part 6).
- **Fits not converged and the control of the approximate search**, per arm, are in out/TABLES.md part 6 (ranges in section 3 above). "voided by the check" is 0 in every 0 and β arm and 0 to 6 in the arms Q.
- **Wall times** in out/TABLES.md are sums of the 25 batch lines of each run-*.stderr, made on two CPU models in many sessions. They decide nothing (plan §7 item 6).
- **The points of every statistic and every Z**, with the not-computable counts and their reasons, per arm: out/TABLES.md part 6.

## 8. How the run was made

### 8.1 The code and the commit

Every session and J built from 43e5a951459a6cda4314e0b7aad0d9d2e7b44829, the commit that holds Change 8, which differs from a43ac31 in PLAN.md only, with `cargo build --release --locked`. J's binary has SHA-256 591e7ce1b0a6e556b6351b54e53c02089932e13ae10025b360d7cb9c3bbf7d8d; `cargo test` on J gave 67 passed, 0 failed, 3 ignored. Every cloud session built c92e5fd077e1b4975d4dc4e962f5b9b8d3b55fe74282780aa0f277d7593838e1 (rustc 1.97.0, glibc 2.39, 4 cores, Intel Xeon at 2.10 or 2.30 GHz). The two binaries are builds on different machines; the identity checks below are on their outputs.

### 8.2 Identity checks, all passed

- J: the 40 probe files and admit.md equal search/ byte for byte; `base D1-0` and `base D1-b` equal 28db08c; the eight hashes of Change 6 §3(e).
- Every one of the 45 cloud sessions: the check of the machine of Change 7 §5, each line with status 0: fma and avx2; `probe D1` and `probe U9` equal search/; `base D1-0` and `base D1-b` equal 28db08c; and, in the 39 B sessions, the eight hashes of Change 6 §3(e) (part 4 of §5 is for J and the B sessions only).
- The 46 base files: the four D files equal 28db08c byte for byte, and the 41 others with a recorded hash equal the hashes of Change 6 §1, made by the stopped job at 5bef9ef on the owner's machine. base-U28-b.tsv alone of the 46 was not compared with an earlier copy: the stopped job's copy is partial and is not compared (Change 6 §1).
- out/check.md: its four rows of the first stop equal 28db08c.
- run-U22-b.tsv was made whole by two sessions, B26 and B35; `cmp` equal, and B26's copy is joined. B26's command exited 24 minutes before its machine was restarted and its SHA256SUMS was made after the restart; no recorded hash witnesses a run file; so the second copy was made as a check the plan allows.
- The rerun: 60 of 60 identical.
- No session recorded a fault status: every recorded status of every session is 0.

### 8.3 J

J ran on the owner's machine, every command under `nice -n 19 taskset -c 0-3`, only the commands of Changes 6 to 8: the build and tests, the check of the machine, `arms`, `admit`, `check`, `tab`, the rerun comparison, and `sha256sum`, `wc -l`, `cmp`, `cp` and git on the pieces. No run, run-*.stderr or rerun file was read before `tab`. Join A was committed and pushed on study/exclusion-join as 825944deb1be65a1de6a6122ea7a40e7ff353305. out/RUNLOG.md holds the lines of `arms`, `admit`, `check` and `tab`.

### 8.4 The sessions

Phase A made the 46 base arms in six sessions, dealt round robin in the order of `study arms $O base`. Phase B made the 60 test arms and their reruns: 30 sessions dealt round robin (B_k: names k and k + 30 of `study arms $O test`; reruns of the arms of B_((k mod 30) + 1)), and nine further sessions that made again what was lost. Every rerun was made by a session other than any that made a complete copy of that arm.

Each session's MACHINE.md and SHA256SUMS are in pieces/<name>/; its pieces are on its branch.

| Session | Branch | Head | CPU | Made, whole | Outcome |
|---|---|---|---|---|---|
| A1 | `claude/ros-photon-sim-exclusion-study-session-a-uo3a7h` | `88e37e84615aadc4210bd3c2d19d4789cef4998e` | 2.30 GHz | base: D1-0, U11-0, U15-0, U19-0, U22-0, U25-0, M7-0, U27-0 | whole |
| A2 | `claude/ros-photon-sim-exclusion-study-session-a-77ql3c` | `10a6c2ecb665721afa503a20a5c468805039b399` | 2.10 GHz | base: D1-b, U11-b, U15-b, U19-b, U22-b, U25-b, M7-b, U27-b | whole |
| A3 | `claude/ros-photon-sim-exclusion-study-session-a-kk415p` | `f252374671edb15238f6d363afd782dc4dff50d7` | 2.10 GHz | base: D3-0, U13-0, U16-0, U20-0, U23-0, M5-0, M8-0, U28-0 | whole |
| A4 | `claude/ros-photon-sim-exclusion-study-session-a-zebyu4` | `ccc8f205588ed6e02204c77210d0b454cc20fb18` | 2.30 GHz | base: D3-b, U13-b, U16-b, U20-b, U23-b, M5-b, M8-b, U28-b | whole |
| A5 | `claude/ros-photon-sim-exclusion-study-session-a-dgxazw` | `87d27111b759b864fa3c05901609b6c310fbfab0` | 2.30 GHz | base: U9-0, U14-0, U17-0, U21-0, U24-0, M6-0, U26-0 | whole |
| A6 | `claude/ros-photon-sim-exclusion-study-session-a-44gsal` | `4a7f8dbf1715fb5aa5092dc12fe613e9ad6435d6` | 2.10 GHz | base: U9-b, U14-b, U17-b, U21-b, U24-b, M6-b, U26-b | whole |
| B1 | `claude/ros-photon-sim-exclusion-study-session-b-qmrjyr` | `e83a7f1404bb08e73a5b0ad0443e7757df591eeb` | 2.10 GHz | arms: D1-0, M5-0; reruns: D1-b, M5-b | whole |
| B2 | `claude/ros-photon-sim-exclusion-study-session-b-b5bbip` | `33d8fe0942294371d81b2b90bb10024d38c453c7` | 2.10 GHz | arms: D1-b, M5-b; reruns: D3-0, M6-0 | whole |
| B3 | `claude/ros-photon-sim-exclusion-study-session-b-b9dyky` | `38aca3764ba7249527952ab30f7db7576435464b` | 2.30 GHz | arms: D3-0, M6-0; reruns: D3-b, M6-b | whole |
| B4 | `claude/ros-photon-sim-exclusion-study-session-b-zjpo2c` | `3e40bab6cd6d8603759bb6eb1b4fc02034385cbc` | 2.30 GHz | arms: D3-b, M6-b; reruns: U9-0, M7-0 | whole |
| B5 | `claude/ros-photon-sim-exclusion-study-session-b-l9tavw` | `b7d9f3ac72d872e3a49ffc95a61f8ac1542395d6` | 2.10 GHz | arms: U9-0, M7-0; reruns: U9-b, M7-b | whole |
| B6 | `claude/ros-photon-sim-exclusion-study-session-b-jvwfah` | `9055e5102725125525dec3ed2aa1a1f5394860c6` | 2.10 GHz | arms: U9-b, M7-b; reruns: U11-0, M8-0 | whole |
| B7 | `claude/ros-photon-sim-exclusion-study-session-b-4jbn9p` | `adae5b3833db6276c01d7b70912b41f0e4443619` | 2.30 GHz | arms: U11-0, M8-0; reruns: U11-b, U26-0 | whole |
| B8 | `claude/ros-photon-sim-exclusion-study-session-b-24us3i` | `21820691b54a126d4f35376da80763866b4de799` | 2.30 GHz | arms: U11-b, U26-0; reruns: U13-0, U26-b | whole |
| B9 | `claude/ros-photon-sim-exclusion-study-session-b-ulndzy` | `aa07b25161a3207110b362c78be053125014074c` | 2.30 GHz | arms: U13-0, U26-b; reruns: U13-b, U27-0 | whole |
| B10 | `claude/ros-photon-sim-exclusion-study-session-b-06wun9` | `529b50652431d60dc30db5d057d77efae31638de` | 2.10 GHz | arms: U13-b, U27-0; reruns: U14-0, U27-b | whole |
| B11 | `claude/ros-photon-sim-exclusion-study-session-b-dub2l0` | `7f8937060726a5517f7d68c0141eeabb9a66b1db` | 2.30 GHz | arms: U14-0, U27-b; reruns: U14-b, U28-0 | whole |
| B12 | `claude/ros-photon-sim-exclusion-study-session-b-ce102v` | `b6b30e238238739fef67389a50be453ef23dc3fb` | 2.30 GHz | arms: U14-b, U28-0; reruns: U15-0, U28-b | whole |
| B13 | `claude/ros-photon-sim-exclusion-study-session-b-sz5zz0` | `0f45c708d51c1b805003a58a97ce9dd1b49068b5` | 2.30 GHz | arms: U15-0, U28-b; reruns: U15-b, Q9 | whole |
| B14 | `claude/ros-photon-sim-exclusion-study-session-b-1qm6m1` | `1f218d08a907e4e07e896d1690ce8076866316b7` | 2.10 GHz | arms: U15-b, Q9; reruns: U16-0, Q11 | whole |
| B15 | `claude/ros-photon-sim-exclusion-study-session-b-47j69g` | `75dc957051beb7e3081130f59a625f3760633571` | 2.30 GHz | arms: U16-0, Q11; reruns: U16-b, Q13 | whole |
| B16 | `claude/ros-photon-sim-exclusion-study-session-b-46cfce` | `0bad4aa9a7892952e3f3afdf8b45ab949bab3827` | 2.30 GHz | arms: U16-b, Q13; reruns: U17-0, Q14 | whole |
| B17 | `claude/ros-photon-sim-exclusion-study-session-b-mh8m6v` | `1db3fa5753e3c039f319fb6b4c57f956dd89dc38` | 2.30 GHz | arms: U17-0, Q14; reruns: U17-b, Q15 | whole |
| B18 | `claude/ros-photon-sim-exclusion-study-session-b-bkk29p` | `c15abc1920bb349f8790601dc6246d43db387776` | 2.30 GHz | arms: U17-b, Q15; reruns: U19-0, Q16 | whole |
| B19 | `claude/ros-photon-sim-exclusion-study-session-b-cwgbzf` | `5cae90bddcdc628fc8c81f7ca1e5fd3d531aaf38` | 2.10 GHz | arms: U19-0, Q16; reruns: U19-b, Q17 | whole |
| B20 | `claude/ros-photon-sim-exclusion-study-session-b-8kg3pe` | `599625e310d78833e5c1a0610863ee40bed1cd45` | 2.10 GHz | arms: U19-b, Q17; reruns: U20-0, Q19 | whole |
| B21 | `claude/ros-photon-sim-exclusion-study-session-b-ldmgoa` | `fc65842c1ce51066b0c6af461e0b2bab7a1b11ce` | 2.10 GHz | arms: U20-0, Q19; reruns: U20-b, Q20 | whole |
| B22 | `claude/ros-photon-sim-exclusion-study-session-b-738qfo` | `98978e9254e5fea46ec3f6d6f2d3bf4a1ed09075` | 2.10 GHz | arms: U20-b, Q20; reruns: U21-0, Q21 | whole |
| B23 | `claude/ros-photon-sim-exclusion-study-session-b-y8wi2w` | `9fd7e755298068ea72ada2aa0de5cf4005292de6` | 2.30 GHz | none | lost: restart during U21-0; nothing joined |
| B24 | `claude/ros-photon-sim-exclusion-study-session-b-80u4iy` | `dafaaa8af3516502c8f2f2dff742fb62cb7e9017` | 2.10 GHz | none | lost: restart during U21-b; nothing joined |
| B25 | `claude/ros-photon-sim-exclusion-study-session-b-2e1usp` | `506593342b0f34501e6516ece744ff2bf0e19c60` | 2.30 GHz | none | lost: restart during U22-0; nothing joined |
| B26 | `claude/ros-photon-sim-exclusion-study-session-b-aiug9x` | `33aca08e3e84a47992ccef63f792f6530dfd2c00` | 2.30 GHz | arms: U22-b | U22-b whole and joined; restart during Q24; reruns not run |
| B27 | `claude/ros-photon-sim-exclusion-study-session-b-hfgk32` | `1c12abe2308ef0aca7596569cffdc27589fce72e` | 2.10 GHz | none | lost: restart during U23-0; nothing joined |
| B28 | `claude/ros-photon-sim-exclusion-study-session-b-mj9etj` | `b2405242d727b52d025a9d8d6519f2e7c6a5bf55` | 2.10 GHz | arms: U24-0, Q26; reruns: U25-0, Q27 | whole |
| B29 | `claude/ros-photon-sim-exclusion-study-session-b-vh16os` | `a3d1e8513437a3c6c1cf22f998ab3f82e86e40f9` | 2.10 GHz | arms: U25-0, Q27; reruns: U25-b, Q28 | whole |
| B30 | `claude/ros-photon-sim-exclusion-study-session-b-6t7fpk` | `19a5650ae2d41b828d154cd2f65ec272d9817d0a` | 2.10 GHz | arms: U25-b, Q28; reruns: D1-0, M5-0 | whole |
| B31 | `claude/ros-photon-sim-exclusion-study-session-b-5bkjyc` | `7dedb5be9f1c1f5d41ed0cd5ddf98435da472336` | 2.10 GHz | none | lost: restart during U21-0; nothing joined |
| B32 | `claude/ros-photon-sim-exclusion-study-session-b-cmw2rq` | `f2995d62b4cdc6f23bb41f12da3be90ca748eca1` | 2.30 GHz | arms: U21-b, Q22; reruns: U22-0, Q23 | whole |
| B33 | `claude/ros-photon-sim-exclusion-study-session-b-npcbv1` | `6752d8f1c7f08dee95d49a0ded78f6494d941520` | 2.10 GHz | arms: U23-0, Q25; reruns: U24-0, Q26 | whole |
| B34 | `claude/ros-photon-sim-exclusion-study-session-b-ecqz4c` | `6b24343444b0b98c953ab4454faf008cece2f944` | 2.30 GHz | arms: U22-0, Q23; reruns: U22-b, Q24 | whole |
| B35 | `claude/ros-photon-sim-exclusion-study-session-b-o7fdl1` | `48117d7424ce7af68d3a919e1f6433dcbda49d8e` | 2.30 GHz | arms: U22-b, Q24; reruns: U23-0, Q25 | whole |
| B36 | `claude/ros-photon-sim-exclusion-study-session-b-im9k29` | `afb3a47fb707830a38dd6386dfe4d97b1c25118c` | 2.30 GHz | arms: U21-0 | whole |
| B37 | `claude/ros-photon-sim-exclusion-study-session-b-fw2b81` | `76fa9c79f7f33e612a9203e9bd4215436320e3c5` | 2.30 GHz | arms: Q21 | whole |
| B38 | `claude/ros-photon-sim-exclusion-study-session-b-3vzy0l` | `2773db60d106cc9948b7112ab33e6ca9671cfbca` | 2.30 GHz | reruns: U21-b | whole |
| B39 | `claude/ros-photon-sim-exclusion-study-session-b-d06ao3` | `cc3113bfbc6b47159da49b022feacd3fd7a16ab8` | 2.10 GHz | reruns: Q22 | whole |

- A first session named A1 was started with a block deal that broke the round robin of Change 7 §4. It was ended before any study command: it made no file, pushed nothing and has no branch. The A1 above is the second, so 46 sessions were started in all.
- A1's commit as pushed was 66e815686e983b4195d9a32079ef676aa3f7bc41. Its message carried a line that named and linked the session. On the owner's decision it was replaced by 88e37e84615aadc4210bd3c2d19d4789cef4998e: the same tree (0c188616b76faae0f91b0144875ec1137d2aa2ac) to the byte, the same parent, author and dates, and a message without that line. The new commit was made on the owner's machine and is not signed; the old one carried the service's signature. The old commit may stay reachable by its hash on the hosting service for a time.

### 8.5 Losses and the cap

Six phase B sessions were hit by a restart of their machine while a `study run` was running: at about 23:17 (B23, 2.30 GHz), 23:28 (B24, 2.10), 23:53 (B27, 2.10), 23:58 (B25, 2.30), 00:12 (B31, 2.10) and 00:26 UTC (B26, 2.30). Each had passed the check of the machine. The command left no status, which is not a fault status (Change 7 §6), so each is a lost session of Change 7 §8. None started the command again; each wrote a note line, found no live process of the program, and pushed its partial files. Those are on the sessions' branches; they were not copied to J's worktree, not used and not read; the checker's scratch checkout held them for `sha256sum -c` and `wc -l` only.

One phase A piece was lost: A5's first `base U26-0` was cut off when its session's tool time limit fell on a loop that held all seven of its arms. A5 made U26-0 again whole in the same session, which the plan allows and its instructions did not. Its copy equals the hash of Change 6 §1. The session's evidence that the first process had ended is a `pgrep` with no process line, run in a tool call before the second start.

Losses against the cap of three (Change 7 §8), counting also the pieces that a lost session never started:
- in two sessions: arms U21-0 and Q21, reruns U21-b and Q22 (of these only U21-0 had run, twice);
- in one session: arms U21-b, Q22, U22-0, Q23, U23-0, Q25 and Q24, and U26-0 of phase A; reruns U22-0, Q23, U22-b, Q24, U24-0, Q26, U23-0 and Q25;
- in three: none.

"Its arms, and its reruns" in Change 7 §8 was read as the pieces a session did not complete: a file complete by Change 7 §6 stands whatever its session did afterwards (A5's six other arms; B26's U22-b).

Remakes: B31 (B23's hand; lost in turn), B32 (B24's), B33 (B27's), B34 (B25's), B35 (B26's whole hand, so that U22-b has a second copy), and, on the owner's word to make the jobs smaller, B36 to B39 with one piece each (arm U21-0, arm Q21, rerun U21-b, rerun Q22).

The coordinator held new starts after the third restart and put it to the owner. B31's end reached the coordinator late: the service's notice of it was read as an early one, of a kind seen before with B14. So B33 to B35 were started at about 00:50 UTC while four pieces already stood at two losses; that broke the coordinator's own bound, not the plan's. None of their pieces was among the four.

### 8.6 Departures of sessions from their instructions

None touches a piece or departs from the plan.
- **Phase A, the loop.** All six A sessions ran the `rec` lines of their step 3 in one loop, A6 in a detached script outside the repository to which no tool limit applied; each arm still had its own line and status. In A5 the tool's limit fell on the loop and cut its seventh arm (8.5). The phase B text then asked for one tool call per line.
- **A guard or wrapper around the lines of step 1 or 2 that never acted** (no line skipped, no "failed at" line, no line altered): B3, B5, B6, B7, B11, B12, B15, B16, B18, B21, B22, B23, B24, B25, B26, B27, B29, B30, B33, B34, B35, B36, B37, B38.
- **A read of MACHINE.md in the same response as a step 3 call, as a separate call,** with the line before ended at status 0 before the next began: B8, B21.
- **Compile output** of `cargo test` and the build sent to files outside the repository and not read: B34, B39.
- **Other statements of sessions about themselves:** B13, a `cd` that carried over in its shell for a moment; B33, a `pkill` of its own waiting command; B39, the progress lines that `study probe` writes to standard error appeared in a call's output (they are not a file of Change 7 §7); B23's note line gives the command with shortened file names.
- **Notices.** The service sent the coordinator an early "done" notice for B14 and for B31; the sessions went on by themselves.

### 8.7 Before the run, and the order of plan §1

- **The stopped job** (Change 6 §1): a local run from 5bef9ef, stopped by the owner. Its files were moved outside the repository unchanged, enter no result and are not committed. Its 45 complete base files are the witnesses of 8.2. A copy of its binary was kept beside them.
- **The order of plan §1** (Change 7 §9 as Change 8 has it): the replicates of Change 6 §2 and §3(e), and those of Change 7 §3(a) and (e), depart from it. Statistics of Section 3 were formed, unread, outside the test pass and before the check.md of the new settings.
- **The rerun** (plan §1 step 6) was made in phase B by sessions other than those whose copies are joined, and compared after `tab` on J (Change 7 §9).

## 9. Files

- [out/](out/): the probe, base and run files, admit.md, check.md, TABLES.md, RUNLOG.md, and rerun/ with the 60 reruns and compare.txt.
- [pieces/](pieces/): MACHINE.md and SHA256SUMS of each of the 45 cloud sessions, the lost ones included.
- [search/](search/): the files of the search (Changes 3, 4).
