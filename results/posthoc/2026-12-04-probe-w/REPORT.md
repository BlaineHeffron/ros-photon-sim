# REPORT: the independent variation of the real oxygen probe

**post hoc: chosen after the second run's output was seen.** This study changes no registered verdict and is not a test. The simulator is a hypothesis, not evidence. Nothing here says whether the real oxygen exponent is zero, and nothing here claims a mechanism.

Written by probe-coder on 2026-12-04; every number below is copied from the files named beside it. Checked by probe-theorist on 2026-12-04T01:34:26-05:00: the 36 cells of the two validation tables against `out/summary.md` and against the theorist's own tabulation of `out/validate.tsv`; the measured values against `out/real.txt`; the placement against `out/place.txt` and against the theorist's own recomputation from `out/validate.tsv`; the 54 frequency cells of Section 5 against `../beta-check/out/TABLES.md`. No difference was found. The theorist changed this paragraph only. Plan: `PLAN.md` (sha256 ee1e1bb0f2d36ad3267b797fd4037436899a41b24e340f652e18b7da7598b636; written 01:24:10, Change 1 at 01:24:57, both −05:00). Run log: `RUNLOG.md`.

## 1. Definitions (PLAN §4, §5; restated, not changed)

All three statistics are computed per run r = a, b, c from the probe series (time column 1 in h, pO₂ column 3). H_r = 22, 18, 16 are the 1 h bins of the published fits.

- **Ŵ_r** is the hour-scale fluctuation. Take m_i, the mean of ln p over samples k = 12i+1 … 12i+12, for i = 1 … H_r. Form the second differences D_i = m_(i−1) − 2m_i + m_(i+1). Then Ŵ_r = median|D_i| / 1.2303911496863134. Under the generator this estimates σ_w, the SD of the hourly AR(1) factor (1 + w_i).
- **K_r** is the collinearity statistic of the beta-check study: the correlation, over the bins, of u_i with u_i·z_i. Here u is the growth curve at truth T0 and z the standardised bin mean of o_r. It is beta-check's `collinearity`, unchanged.
- **σ_lin,r** is the linearised SD of β̂ that the L2 fit would have on run r at truth T0 (β = 0), with the generator's noise and this probe as the oxygen series. The formula is √[(MΣMᵀ)_ββ] with M = (JᵀWJ)⁻¹JᵀW, J the 7-column Jacobian of the exact bin values, and W and Σ as given in PLAN §5.2.

Program: `code/`. `prepare.sh` copies the merged sources at 9c153acfebc2fc6bf1fc3d1eaaa34fdc3d0ad78b. The only additions are a 1-line dispatch in `main.rs` and a 3-line module hook in `driver.rs`. `reuse.rs` (record_sd and collinearity) is cut unchanged from `beta-check/code/study.rs`. The study code itself is `probe.rs`. `place.py` does the calibration of PLAN §7. Binary sha256 5832af19ebff9e60d0f798d63950af6ca01abd682423450b939612edfdb26763.

## 2. Validation on synthetic series (PLAN §6)

`probe-w probe validate` made 30,003 series from `record_sd` at truth T0, depths 0.3/0.7/0.4 and the real lengths. The levels were w = 0, 0.015, 0.03, 0.06, 0.1 and 0.2, with N = 2,000 per level and run (1 at w = 0) and seeds 20e6 + 1e6·l + 1e5·r + j. Output: `out/validate.tsv` (sha256 0a9e198dd74dca28ab172d80e64d3182cb1fb3eb4bfa0455320981ce3a754ffa); summary in `out/summary.md`.

Ŵ, median (5 % to 95 %), from `out/summary.md`:

| w | run a | run b | run c |
|---|---|---|---|
| 0 | 0.0026 | 0.0096 | 0.0057 |
| 0.015 | 0.0185 (0.0114 to 0.0281) | 0.0236 (0.0147 to 0.0353) | 0.0219 (0.0123 to 0.0343) |
| 0.03 | 0.0343 (0.0214 to 0.0519) | 0.0427 (0.0255 to 0.0660) | 0.0376 (0.0208 to 0.0604) |
| 0.06 | 0.0633 (0.0379 to 0.0946) | 0.0761 (0.0449 to 0.1194) | 0.0669 (0.0363 to 0.1076) |
| 0.1 | 0.1024 (0.0601 to 0.1580) | 0.1159 (0.0655 to 0.1821) | 0.1056 (0.0573 to 0.1724) |
| 0.2 | 0.2027 (0.1177 to 0.3135) | 0.2163 (0.1239 to 0.3481) | 0.2096 (0.1122 to 0.3444) |

σ_lin, median (5 % to 95 %):

| w | run a | run b | run c |
|---|---|---|---|
| 0 | 1.8116 | 0.5846 | 1.6194 |
| 0.015 | 1.2489 (0.8958 to 1.8901) | 0.5544 (0.4657 to 0.6864) | 1.3109 (0.9695 to 1.9796) |
| 0.03 | 0.7603 (0.5252 to 1.1598) | 0.4792 (0.3633 to 0.6769) | 0.9034 (0.6194 to 1.4704) |
| 0.06 | 0.4053 (0.2856 to 0.6151) | 0.3442 (0.2443 to 0.5225) | 0.5080 (0.3339 to 0.8448) |
| 0.1 | 0.2483 (0.1698 to 0.3733) | 0.2266 (0.1588 to 0.3502) | 0.3061 (0.2031 to 0.5208) |
| 0.2 | 0.1221 (0.0780 to 0.1925) | 0.1167 (0.0749 to 0.1901) | 0.1522 (0.0925 to 0.2629) |

Checks (all passed; the theorist recomputed 2 to 6 independently):
1. Hand case: for ln p quadratic in the hour, the program gives Ŵ = 0.007639846891288851 against 2|c|/1.2303911496863134 = 0.00763984689128861.
2. At w = 0: Ŵ 0.002636, 0.009596, 0.005742; K 0.3433, 0.2570, 0.1252; σ_lin 1.8116, 0.5846, 1.6194.
3. Against the theorist's independent design calculation: every median of Ŵ is within 1.4 % and every 5 %/95 % point within 4.4 %. For σ_lin the medians are within 1.3 % and the 5 %/95 % points within 5.8 % (theorist's figures).
4. **Recovery.** At every level w > 0 and in every run, the median of Ŵ lies between 0.95·w and 1.7·w, and the 5 % to 95 % range lies inside 0.5·w to 2.6·w. The largest median/w is 1.570 (run b, 0.015); the smallest q05/w is 0.561 (c, 0.2); the largest q95/w is 2.352 (b, 0.015). At w = 0, Ŵ ≤ 0.010 in all three runs.
5. The medians of Ŵ rise with w and the medians of σ_lin fall with w, in all three runs.
6. The real reading path was run on synthetic files: level 0.03, replicate 0, written in the real dialect under `synthfile/data` and read by `probe real`. Ŵ equalled the in-memory values exactly; K and σ_lin agreed to within 2·10⁻⁷ relative. Two runs gave byte-identical output.

## 3. The measurement (once)

Command, run once at 2026-12-04T01:31:43−05:00 (exit 0):

```
code/target/release/probe-w probe real <dataset> <worktree>/data/README.md > out/real.txt 2>&1
python3 -I code/place.py out/validate.tsv out/real.txt > out/place.txt
```

`out/real.txt` (sha256 d568ce57ec6c44f50615dd9361ee503aeaad95902fe114cf46a5361a7a93a5be): all three SHA-256 match data/README.md; rows 284, 238 and 208; layout check passed in all three files.

| Run | Ŵ_r | K_r | σ_lin,r |
|---|---|---|---|
| a | 0.020419481981526395 | −0.4711016109778703 | 0.19375329196470498 |
| b | 0.03463453819479337 | −0.36101763559115013 | 0.2638685267417447 |
| c | 0.028907625465885035 | −0.6062348387135365 | 0.3551481481910997 |

## 4. Where the measurements place the probe (`out/place.txt`, sha256 a69f12d98b59006d309f58a93e0aebae07594634593f9d8fed2088460403fdb0)

The intervals describe how the estimator scatters under the generator with the synthetic smooth part. They are not confidence intervals for a property of the real probe, which is a single series.

| Run | ŵ* (by Ŵ) | [w_lo, w_hi] | Placement by Ŵ (PLAN §7) | ŵ^I (by σ_lin) | [w^I_lo, w^I_hi] | Placements agree |
|---|---|---|---|---|---|---|
| a | 0.01684 | [0.01046, 0.02848] | close to no arm: between w = 0 and 0.03 (q05(0.015) 0.01139 ≤ Ŵ_a < q05(0.03) 0.02144) | 0.14323 | [0.09174, 0.19932] | no |
| b | 0.02369 | [0.01463, 0.04413] | w = 0.03 (arms 6, 8) | 0.08732 | [0.05507, 0.15393] | no |
| c | 0.02167 | [0.01217, 0.04569] | w = 0.03 (arms 6, 8) | 0.09029 | [0.05776, 0.16424] | no |

Fraction of the 2,000 synthetic values at or below the measured one, by level w = 0, 0.015, 0.03, 0.06, 0.1, 0.2:
- Ŵ: a 1.0000, 0.6330, 0.0385, 0.0005, 0.0000, 0.0000; b 1.0000, 0.9385, 0.2315, 0.0130, 0.0010, 0.0000; c 1.0000, 0.8405, 0.2165, 0.0100, 0.0015, 0.0000.
- σ_lin: a 0.0000, 0.0000, 0.0000, 0.0000, 0.1495, 0.9530; b 0.0000, 0.0000, 0.0000, 0.1030, 0.7285, 0.9975; c 0.0000, 0.0000, 0.0000, 0.0860, 0.6730, 0.9955.

**Outcome for run a: B of PLAN §10.** By its hour-scale fluctuation, the real probe of run a lies between the arms w = 0 and w = 0.03 and is close to neither. Arms 6 to 9 bracket it. By σ_lin, its interval [0.092, 0.199] contains w = 0.1 (arms 1, 2, 3) and neither 0 nor 0.03.

**The two placements disagree** in all three runs. For each run, σ_lin places the probe at a higher w than Ŵ does. Following PLAN §10:
- The generator's probe (a smooth part that returns to 1, times an hourly fluctuation) does not describe the real probe.
- The SD of β̂_a that the beta-check study attaches to the arms placed by Ŵ (arms 6 to 9) does not carry over to the real probe.
- The arm placed by σ_lin (w = 0.1, arms 1 to 3) matches the real probe only in the linearised scatter of β̂_a. Its other frequencies (rungs earned, the whole pattern, the band of F) were made with a probe of a different kind and are not known for a probe like the real one.

The optional arm of PLAN §8 is not run. Run a is close to no arm, but its two placements do not agree; `out/place.txt` reports the condition as False.

Runs b and c are placed by Ŵ at w = 0.03; run a is placed between the arms. So, as PLAN §7 requires, the report states that the statistics of the three ladders (S7 to S12) at one common w do not describe the three runs. The Ŵ intervals of the three runs do overlap (between 0.0146 and 0.0285).

## 5. What the beta-check tables say for those arms (copied from `../beta-check/out/TABLES.md`)

These frequencies are statements of the generator about synthetic probes. They are shown with β = 0 and β = −0.4576264673839577 side by side, with no preference between the two truths. OBS = −0.4576264673839577.

By Ŵ, bracketing arms (primary ladder only, N = 100):

| Statistic | Arm 7 (w = 0, β = 0) | Arm 9 (w = 0, β = OBS) | Arm 6 (w = 0.03, β = 0) | Arm 8 (w = 0.03, β = OBS) |
|---|---|---|---|---|
| S1 SD of β̂_a | 1.6997 | 2.0329 | 0.8810 | 1.1592 |
| S2 β̂_a ≤ OBS | 34/100 = 34.0 ± 4.7 % | 50/100 = 50.0 ± 5.0 % | 28/100 = 28.0 ± 4.5 % | 55/100 = 55.0 ± 5.0 % |
| S3 abs(β̂_a) ≥ abs(OBS) | 79/100 = 79.0 ± 4.1 % | 82/100 = 82.0 ± 3.8 % | 52/100 = 52.0 ± 5.0 % | 69/100 = 69.0 ± 4.6 % |
| S4 β̂_a < 0 | 45/100 = 45.0 ± 5.0 % | 59/100 = 59.0 ± 4.9 % | 54/100 = 54.0 ± 5.0 % | 73/100 = 73.0 ± 4.4 % |
| S5 (iv) pass | 39/100 = 39.0 ± 4.9 % | 26/100 = 26.0 ± 4.4 % | 43/100 = 43.0 ± 5.0 % | 22/100 = 22.0 ± 4.1 % |
| S6 fall on run a L1→L2 ≥ 5.0951 | 3/100 = 3.0 ± 1.7 % | 3/100 = 3.0 ± 1.7 % | 2/100 = 2.0 ± 1.4 % | 7/100 = 7.0 ± 2.6 % |
| S7 L1 earns, primary (a) | 100/100 = 100.0 % (≥ 97.0 % one-sided 95 %) | 99/100 = 99.0 ± 1.0 % | 99/100 = 99.0 ± 1.0 % | 99/100 = 99.0 ± 1.0 % |
| S8 L2 earns, primary (a) | 2/100 = 2.0 ± 1.4 % | 6/100 = 6.0 ± 2.4 % | 1/100 = 1.0 ± 1.0 % | 20/100 = 20.0 ± 4.0 % |

By σ_lin, the arm at w = 0.1 (N = 300, three ladders):

| Statistic | Arm 1 (w = 0.1, β = 0) | Arm 2 (w = 0.1, β = OBS) |
|---|---|---|
| S1 SD of β̂_a | 0.2635 | 0.3095 |
| S2 β̂_a ≤ OBS | 17/300 = 5.7 ± 1.3 % | 141/300 = 47.0 ± 2.9 % |
| S3 abs(β̂_a) ≥ abs(OBS) | 34/300 = 11.3 ± 1.8 % | 142/300 = 47.3 ± 2.9 % |
| S4 β̂_a < 0 | 144/300 = 48.0 ± 2.9 % | 279/300 = 93.0 ± 1.5 % |
| S5 (iv) pass | 155/300 = 51.7 ± 2.9 % | 21/300 = 7.0 ± 1.5 % |
| S6 fall on run a L1→L2 ≥ 5.0951 | 4/300 = 1.3 ± 0.7 % | 71/300 = 23.7 ± 2.5 % |
| S7 L1 earns, primary (a) | 299/300 = 99.7 ± 0.3 % | 300/300 = 100.0 % (≥ 99.0 % one-sided 95 %) |
| S8 L2 earns, primary (a) | 2/300 = 0.7 ± 0.5 % | 108/300 = 36.0 ± 2.8 % |
| S10 β̂_a, β̂_b, β̂_c all < 0 | 31/300 = 10.3 ± 1.8 % | 238/300 = 79.3 ± 2.3 % |
| S11 whole observed pattern | 0/300 = 0.0 % (≤ 1.0 % one-sided 95 %) | 22/300 = 7.3 ± 1.5 % |
| S12 S11 and β̂_a ≤ OBS | 0/300 = 0.0 % (≤ 1.0 % one-sided 95 %) | 15/300 = 5.0 ± 1.3 % |

Because the placements disagree (Section 4), neither table is the generator's statement for a probe like the real one. The first table rests on the hour-scale fluctuation alone. In the second, only S1 corresponds to the real probe, and only through the linearised σ_lin. The theorist's linearisation gave an RMS σ_lin of 0.261 in run a at w = 0.1, against 0.2635 from the full fits (PLAN §5.2).

**K.** The measured K is −0.471, −0.361 and −0.606 (a, b, c). Beside it:
- beta-check medians: arm 1 0.229, 0.241, 0.110; arm 6 0.326, 0.258, 0.089; arm 7 0.343, 0.257, 0.125;
- the spec's 0.5, 0.9, 0.

In every run the measured K lies below the 10 % point of the validation's K at every level (lowest 10 % points: a −0.1904, b −0.1386, c −0.4908, all at w = 0.2; `out/summary.md`).

## 6. Predictions (PLAN §9, written before the files were opened) beside the outcome

| # | Statistic | Predicted (range) | Measured | Holds |
|---|---|---|---|---|
| Q1 | Ŵ_a | 0.012 (0.004 to 0.040) | 0.0204 | yes |
| Q2 | Ŵ_b; Ŵ_c | 0.015 (0.005 to 0.060); 0.012 (0.004 to 0.050) | 0.0346; 0.0289 | yes; yes |
| Q3 | Placement of run a by Ŵ | at arm 0, or between 0 and 0.03; not at 0.1 or above | between 0 and 0.03 | yes |
| Q4 | σ_lin,a | 0.27 (0.12 to 0.70) | 0.194 | yes |
| Q5 | σ_lin,b; σ_lin,c | 0.30 (0.12 to 0.60); 0.70 (0.25 to 1.40) | 0.264; 0.355 | yes; yes |
| Q6 | Agreement of the placements, run a | do not agree; σ_lin places at the higher w | do not agree; ŵ^I 0.143 above ŵ* 0.017 | yes |
| Q7 | K | negative in a and b (mock −0.5 to −0.8); at least two of three differ from 0.5, 0.9, 0 by > 0.2 | −0.471, −0.361 (both negative; both above the mock range); all three differ by > 0.2 | yes |

Every measured value lies inside its predicted range. The point predictions for Ŵ were lower than the measured values in all three runs; the point predictions for σ_lin were higher in all three runs.

## 7. What cannot be said (PLAN §11)

- Nothing about the real exponent, and nothing about why the probe varies as it does.
- Ŵ and its interval are calibrated on the generator's smooth part and time structure (one value per hour, neighbour correlation e⁻¹). A real fluctuation with a different correlation time is read on the wrong scale. For white noise on the 1 h grid, Ŵ reads about 1.34 times too high; for a neighbour correlation of 0.8, it reads about half.
- σ_lin is a first-order property of the probe under a simulator whose model is exactly true and whose noise is 5 % per hour. The real misfit is structured. σ_lin is not an error bar for −0.4576.
- The beta-check frequencies were made with synthetic probes. Placing the real probe at an arm does not make the arm's probe the real one, and here the two placements disagree. Arms 6 to 9 have the primary ladder only (N = 100).
- K is the beta-check study's reading of a sentence of the spec that records no definition.
- The truths are fitted values of the same run. All of this is post hoc.
- The probe time column is assumed to share its zero with the photon file (spec A1.3, unsupported assumption); the bins of this study rest on it.

## State of knowledge

On 2026-12-04 at 01:31:43 −05:00, the program `code/target/release/probe-w` (sha256 5832af19…6763) opened three dataset files, once, through the repository's reader `data::load`. No participant opened them in any other way. The files, under <dataset>/, were:
- `Fig4/4a/a_bioreactor_yeast-wt-YPD_probes.csv`
- `Fig4/4a/b_bioreactor_yeast-wt-YPD_probes.csv`
- `Fig4/4a/c_bioreactor_yeast-wt-YPD_probes.csv`

The reader parses all five columns of each file. Only column 1 (time) and column 3 (pO₂) enter any statistic or output. No photon file was opened, and `run` and `check` were not run on the dataset.

The numbers that were looked at are:
- per file, its SHA-256 (matching data/README.md), its row count (284, 238, 208) and "layout ok";
- per run, Ŵ, K and σ_lin as in Section 3;
- the quantities `place.py` derived from these and the synthetic validation, as in Section 4: fractions at or below, ŵ*, [w_lo, w_hi], ŵ^I, [w^I_lo, w^I_hi], the placements, the agreement and the optional-arm condition.

No pO₂ value, time, hourly mean, second difference, bin value or Jacobian column of the real series was printed, plotted or looked at. Before the files were opened, the theorist's knowledge of the probes was limited to what PLAN §9 lists, all of it from the repository.
