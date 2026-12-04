# PLAN: the independent variation of the real oxygen probe

**post hoc: chosen after the second run's output was seen.** This study changes no registered verdict and is not a test. The simulator is a hypothesis, not evidence. No sentence of this study says that the real oxygen exponent is or is not zero, and none claims a mechanism.

Written by probe-theorist on 2026-12-04T01:24:10-05:00, before any real probe file is opened by either participant of this study. At this time the scratch directory holds this file and the theorist's design calculation (`theorist/design.js`, `theorist/design.txt`), which uses synthetic series only. Later changes are appended under "Changes" with their reason and date; nothing above that line is edited.

## 1. What is asked

The beta-check study (`../beta-check/REPORT.md`) found that the scatter of the fitted exponent β̂_a under the repository's generator is set mostly by one synthetic choice, the standard deviation of the probe fluctuation w: SD of β̂_a 0.2635, 0.8810 and 1.6997 at w = 0.1, 0.03 and 0 (arms 1, 6, 7). This study measures where the real probes of runs a, b and c lie on that scale. The owner authorised opening the three probe files, and only those, on 2026-12-04.

It answers one question: to which synthetic arm does the real probe correspond? It does not answer whether the real exponent differs from zero.

## 2. The generator's probe (what w is)

`record` of `src/main.rs` (and `record_sd` of the beta-check harness, which is the same with the SD as an argument) makes the probe series of a run of `rows` seconds as follows.

- Samples k = 1 … ⌈rows/300⌉ at t_k = k/12 h (every 300 s, the first at 300 s). The real files have this layout: 284, 238 and 208 rows, first time 0.083333 h (spec, Section A).
- Value p_k = (1 − d·u(t_k)·φ(t_k)) · (1 + w_i), with i = ⌈t_k⌉ − 1, so one w_i for the 12 samples with i h < t ≤ (i + 1) h.
- Smooth part: 1 − d·u·φ, with (u, φ) the growth curve of Eq. 3 at the truth, and d = 0.3, 0.7, 0.4 for runs a, b, c. It dips while the cells grow and returns to 1 at the arrest.
- Fluctuation: w is a stationary Gaussian AR(1) series on the 1 h grid with standard deviation σ_w (0.1 as merged) and correlation e⁻¹ between neighbouring hours. It is constant inside an hour and independent of the growth curve.
- The fit takes o_r(t) = p(t)/p_ref at every second by linear interpolation, p_ref the mean of the samples with 1 h ≤ t ≤ 2 h, and averages the model over each 1 h bin. A constant factor of p (the gain) only rescales G.

So σ_w is the standard deviation, on the 1 h grid, of the part of ln p that varies from one hour to the next independently of the smooth part. That is the quantity the primary statistic estimates.

## 3. Inputs

Real data, per run r = a, b, c: file `Fig4/4a/{a,b,c}_bioreactor_yeast-wt-YPD_probes.csv` under the dataset directory, read by the repository's `data::load` (indices 3, 4, 5), column 1 (time, h) and column 3 (pO₂) only, taken as `driver::run` takes them (`data::col(rows, 0)`, `data::col(rows, 2)`). The SHA-256 that `data::load` returns is compared with `data/README.md` before any statistic is formed; on a mismatch the program stops.

From the published record `results/2026-12-03-second-run/run.stdout` (no photon file is opened):

- 1 h bins of the fits: centres 1.5 to 22.5 h in run a, 1.5 to 18.5 h in run b, 1.5 to 16.5 h in run c. So H_r = 22, 18, 16, and the bins are i = 1 … H_r, bin i covering i h to (i + 1) h.
- Rows of the photon files (as `driver.rs` REAL and the beta-check harness have them): 85,043, 71,170, 62,142.
- Truth T0 of the beta-check study, the L1 row of the primary ladder to four decimals: μ₀ = 0.2996 h⁻¹, κ = 0.0687, c_μ = 0.9771, β = 0; (A, G, t_½) = (18.6933, 1545.0255, 9.9968) for a, (57.2064, 2030.5179, 10.3512) for b, (504.0382, 1919.5976, 10.5894) for c; F = 76.87937116815307 cps, T_e = 9.637668169384948 h, t₀ = 0, s = 0.05.

**Layout check (structure only).** For every sample k (1-based, file order): |12·t_k − k| ≤ 0.01. The file has at least 12·(H_r + 1) samples. Every p_k with 13 ≤ k ≤ 12·(H_r + 1) is finite and positive. If a check fails, the program prints which check and which run, prints no value, and stops; the study then stops and reports.

## 4. Primary statistic: Ŵ_r, the hour-scale fluctuation

Per run r, over 1 h < t ≤ (H_r + 1) h, which is the span of the bins the fits use (to 23 h, 19 h, 17 h).

1. Hourly means of the logarithm: m_i = (1/12)·Σ ln p_k over k = 12i + 1 … 12i + 12, for i = 1 … H_r. These are the 12 samples to which the generator applies w_i.
2. Second differences: D_i = m_(i−1) − 2·m_i + m_(i+1), for i = 2 … H_r − 1 (20, 16 and 14 values).
3. Ŵ_r = median_i |D_i| / c, with c = Φ⁻¹(0.75)·√(6 − 8ρ + 2ρ²) = 1.2303911496863134, ρ = e⁻¹. The median of an even number of values is the mean of the two middle ones.

Why this estimates σ_w under the generator. m_i is the hourly mean of ln(smooth part) plus ln(1 + w_i). For an AR(1) series with neighbour correlation ρ the second difference has variance (6 − 8ρ + 2ρ²)·σ_w², and for a Gaussian variable the median of the absolute value is Φ⁻¹(0.75) times the SD. The second difference removes a level and a slope, so the gain and any slow trend drop out. The median is used because the smooth part turns sharply in the two to four hours around the arrest, where its own second differences reach 0.1 to 0.4 (`design.txt`: a root mean square in place of the median gives 0.021, 0.070 and 0.034 at w = 0). ln o_r and ln p differ by a constant, which D removes.

What it does not do. It assumes the generator's time structure (one value per hour, neighbour correlation e⁻¹). For a fluctuation that is white on the 1 h grid it reads 1.34 times too high; for a neighbour correlation of 0.8 it reads about half. It does not see variation slower than a few hours, whether or not that variation is a function of growth. Statistic 3 covers that.

Expected behaviour on the generator (theorist's design calculation, `theorist/design.txt`; truth T0, depths 0.3, 0.7, 0.4, real lengths; 20,000 probes per level; a port of the generator in JavaScript, not the repository's code):

| w | run a: median (5 % to 95 %) | run b | run c |
|---|---|---|---|
| 0 | 0.0026 (one value) | 0.0096 | 0.0057 |
| 0.015 | 0.0185 (0.0111 to 0.0280) | 0.0236 (0.0145 to 0.0355) | 0.0219 (0.0124 to 0.0341) |
| 0.03 | 0.0344 (0.0205 to 0.0516) | 0.0425 (0.0249 to 0.0657) | 0.0380 (0.0213 to 0.0599) |
| 0.06 | 0.0635 (0.0380 to 0.0962) | 0.0764 (0.0438 to 0.1183) | 0.0676 (0.0371 to 0.1079) |
| 0.1 | 0.1030 (0.0618 to 0.1580) | 0.1176 (0.0672 to 0.1836) | 0.1062 (0.0577 to 0.1729) |
| 0.2 | 0.2054 (0.1218 to 0.3220) | 0.2158 (0.1210 to 0.3485) | 0.2080 (0.1104 to 0.3470) |

So the estimator has a floor at w = 0 (the curvature of the smooth part: 0.003, 0.010, 0.006), an upward bias of 3 to 18 % at w = 0.1 and 15 to 42 % at w = 0.03 (largest in run b, whose dip is deepest), and a scatter of about −40 % to +55 % (5 % to 95 %), which comes from having 14 to 20 second differences. The three arm levels 0, 0.03 and 0.1 are a factor of three apart and are separated in run a (95 % point at 0.03 below the 5 % point at 0.1).

## 5. Two further statistics

### 5.1 K_r, collinearity as the beta-check study defined it

K_r = the correlation, over the kept 1 h bins of run r, of u_i with u_i·z_i. u_i is u of Eq. 3 at the bin centre with μ₀, κ and t_½,r of T0. z_i is the mean of o_r over the seconds of bin i, minus its mean over the bins, divided by its SD over the bins (population SD). This is the function `collinearity` of `../beta-check/code/study.rs`, used unchanged, on the series of Section 5.2.

Why this one. The spec says "correlation of N with N·z is about 0.5 in run a, 0.9 in run b, 0 in run c" (Section 4.2) and "Collinear with growth in run b (0.9)" and records no definition. The beta-check study took the literal reading above and found about 0.23, 0.24 and 0.11 on synthetic probes (0.343, 0.257, 0.125 at w = 0), which does not reproduce the spec's 0.9. With the same function on the real probes there are three sets of numbers under one definition. The other candidate, the correlation of ln o_r with the growth curve, would be a fourth definition with nothing to set it beside; the limit is two further statistics, and statistic 3 already measures how far the probe can be imitated by the growth parameters.

It bears on the question in this way: K hardly moves with w (design: 0.343 at w = 0, median 0.203 at w = 0.1 in run a), so it does not place the probe among the arms. It says whether the smooth part of the synthetic probe resembles the real one.

### 5.2 σ_lin,r, the linearised scatter of β̂ with the probe of run r

This is the calculation that gave the beta-check predictions P1, P27 and P28 (linearised 0.263, 0.83, 1.79 against 0.2635, 0.8810, 1.6997 found), with the probe as its only input that is not a constant of this plan.

1. Series d_r: `data::grid(y, out, 3600, Some((t, p)))` with y of the run's row count (its values are not used), out[j] true for j < 1800 (the 0.5 h rule) and false elsewhere. No other exclusion: the real exclusions are in the photon files, which are not opened. The kept bins must be i = 1 … H_r; if not, stop.
2. C_i(θ) = `bins(d_r, shape, nuisance, x, false)`, the exact bin value of Eq. 10, with θ = (μ₀, κ, c_μ, β, A, G, t_½) and x = (F, T_e, t₀, s) of Section 3.
3. J_ij = ∂C_i/∂θ_j at θ = T0 of run r, by central differences with step h_j = 10⁻⁶·max(|θ_j|, 0.1). All seven columns.
4. Weights of the fit: W_i = 1/(C_i/3600 + (0.05·C_i)²). Noise of the generator: Σ_ij = δ_ij·C_i/3600 + 0.05²·C_i·C_j·e^(−|i−j|).
5. M = (JᵀWJ)⁻¹JᵀW. σ_lin,r = √[(M Σ Mᵀ)_ββ].

In words: the SD that β̂ of the L2 fit calibrated on run r would have, to first order, if the model were exactly true with β = 0 at the L1 values of the record, the noise were the generator's, and the oxygen series were this probe. At β = 0 the probe enters only through the column ∂C/∂β, the bin mean of σ_r·ln o_r. A probe that the growth parameters can imitate gives a large σ_lin; a probe with variation they cannot imitate, fast or slow, gives a small one.

It ignores the bounds, the S2 calibration, convergence and all non-linearity, as the beta-check linearisation did. It is a property of the probe under the simulator. It is not a standard error of the real β̂: the real residuals are structured and several times larger than the generator's (beta-check REPORT, Section 7).

Expected behaviour on the generator (design calculation, 2,000 probes per level, 20 points per bin in place of the seconds):

| w | run a: median (5 % to 95 %) | run b | run c |
|---|---|---|---|
| 0 | 1.811 (one value) | 0.585 | 1.619 |
| 0.015 | 1.242 (0.887 to 1.913) | 0.553 (0.462 to 0.689) | 1.319 (0.967 to 1.914) |
| 0.03 | 0.760 (0.534 to 1.155) | 0.482 (0.365 to 0.694) | 0.892 (0.626 to 1.441) |
| 0.06 | 0.402 (0.284 to 0.615) | 0.340 (0.241 to 0.519) | 0.507 (0.337 to 0.844) |
| 0.1 | 0.247 (0.169 to 0.368) | 0.224 (0.156 to 0.353) | 0.309 (0.200 to 0.523) |
| 0.2 | 0.121 (0.078 to 0.182) | 0.117 (0.078 to 0.186) | 0.153 (0.093 to 0.269) |

The root mean square over probes in run a is 1.811, 0.815 and 0.261 at w = 0, 0.03 and 0.1, beside the SD of β̂_a that the full fits of the beta-check study gave: 1.6997, 0.8810 and 0.2635.

## 6. Validation on synthetic series (before any real file is opened)

Done by the coder with the program that will read the real files; checked by the theorist.

- **Series.** The probe series (t, p) that `record_sd` returns, at truth T0, depths 0.3, 0.7, 0.4 and the real lengths, at w = 0, 0.015, 0.03, 0.06, 0.1 and 0.2 (the three arm levels, one between each pair, one above). N = 2,000 per level and run (1 at w = 0, where the series is the same every time). A probe-only copy of the generator may be used if it returns the same (t, p) as `record_sd` for the same seed, shown for three seeds per run at w = 0.1.
- **Seeds.** Level index l = 0 … 5, run index r = 0, 1, 2, replicate j: `StdRng::seed_from_u64(20_000_000 + 1_000_000·l + 100_000·r + j)`. No beta-check seed is that large.
- **Output.** One line per series: level, run, replicate, seed, Ŵ, K, σ_lin, in full precision. From it, per run and level: median, mean, SD, 5 % and 95 % points of Ŵ and of σ_lin (also its root mean square); median, 10 % and 90 % points of K. Quantile q of n sorted values: linear interpolation at position q·(n − 1).
- **Checks the theorist makes.**
  1. By hand: for ln p_k = a + b·i + c·i² (i the hour of sample k) every D_i is 2c, so Ŵ = 2|c|/1.2303911496863134.
  2. At w = 0: Ŵ = 0.0026, 0.0096, 0.0057 to the digits shown; K = 0.343, 0.257, 0.125 (also arm 7 of the beta-check tables); σ_lin within 2 % of 1.811, 0.585, 1.619.
  3. The tables of Sections 4 and 5.2: each median of Ŵ within 6 % or 0.001 of the design value, each 5 % and 95 % point within 10 % or 0.002; each median of σ_lin within 6 %, each 5 % and 95 % point within 12 %. The design calculation is an independent implementation, so agreement checks both.
  4. **Recovery.** The estimator recovers the synthetic w within the scatter stated in Section 4: at each level w > 0 and each run, the median of Ŵ lies between w and 1.6·w, and the 5 % to 95 % range lies inside 0.55·w to 2.6·w. At w = 0, Ŵ ≤ 0.010.
  5. The quantile curves used in Section 7 are monotone in w (rising for Ŵ, falling for σ_lin).
  6. **The real path, on a synthetic file.** One synthetic series per run (w = 0.03, replicate 0) is written in the layout of a real probe file (";", decimal comma, five columns, times rounded to 10⁻⁶ h) into a new directory under the scratch directory, with the real relative file names, and read through `data::load` by the same command that will read the real files, with the hash check pointed at a table made for those three files. Ŵ must equal the in-memory value exactly; K and σ_lin to 10⁻⁴ relative (the times are rounded). The command is run twice and its output compared byte for byte; that is the evidence that the real output is reproducible from its command, since the real command is run once.
- If a check fails, the program is corrected and the validation repeated, on synthetic series only. If check 3 or 4 fails with a correct program, the design calculation is wrong; the theorist says so under "Changes" and the validation tables of the coder stand, since Section 7 uses only those.

## 7. The real measurement, its uncertainty, and where it places the probe

One command, run once, after the theorist has accepted the validation in the room. It prints, per run, and nothing else about the series: the file name, its SHA-256 and whether it matches; the number of rows read and that the layout check passed; Ŵ_r, K_r, σ_lin,r in full precision. The dataset directory is passed as an argument; nothing is written in it and nothing is run from inside it. No m_i, D_i, pO₂ value, time, bin value or column of J is printed, plotted or looked at, by the program or otherwise.

**Uncertainty of Ŵ_r** is a calibration against the coder's validation table of the same run. Let q05_r(w), med_r(w), q95_r(w) be the 5 %, 50 % and 95 % points of Ŵ at the six levels, joined by straight lines between levels (at w = 0 all three are the one value).
- ŵ*_r = the w at which med_r(w) = Ŵ_r: the generator's w for which the measured value is the typical one. 0 if Ŵ_r is at or below the value at w = 0.
- [w_lo, w_hi]_r = from the w at which q95_r(w) = Ŵ_r to the w at which q05_r(w) = Ŵ_r: the levels of the generator for which the measured value lies between the 5 % and 95 % points. w_lo = 0 if Ŵ_r is at or below the value at w = 0, and then w_hi = 0 too. Beyond the table the end is given as "> 0.2".
- Also printed: for each of the six levels, the fraction of the 2,000 synthetic values that are at or below Ŵ_r.

This interval is the scatter of the estimator under the generator with the synthetic smooth part. It is not a confidence interval for a property of the real probe, which is one series and has no ensemble.

**Uncertainty of σ_lin,r.** None is attached: it is a fixed function of the probe series and of the constants of Section 3. Its place among the arms is given the same way, with the roles reversed because it falls with w: ŵ^I_r from the medians, and [w^I_lo, w^I_hi]_r from the w at which q05_r(w) = σ_lin,r to the w at which q95_r(w) = σ_lin,r. A value above that of w = 0 is reported as "less than the w = 0 arm", a value below the 5 % point at 0.2 as "> 0.2".

**K_r** is given beside the beta-check medians per arm and the spec's 0.5, 0.9, 0, with no interval.

**Placement, by Ŵ, per run.** With the validation quantiles of that run:
- at arm w = 0 (arms 7, 9) if Ŵ_r < q05_r(0.015);
- at arm w = 0.03 (arms 6, 8) if q05_r(0.03) ≤ Ŵ_r ≤ q95_r(0.03);
- at arm w = 0.1 (arms 1, 2, 3) if q05_r(0.1) ≤ Ŵ_r ≤ q95_r(0.1);
- otherwise between two arms, or above 0.1, and close to none. If two of the ranges overlap and Ŵ_r lies in both, both arms are named.

Run a decides which beta-check tables are quoted for β̂_a, since β̂_a and the primary ladder are calibrated on run a. Runs b and c are reported the same way; if they are placed differently from run a, the report says that the statistics of the three ladders (S7 to S12) at one common w do not describe them.

**Agreement of the two placements.** The placements agree for run r if [w_lo, w_hi]_r and [w^I_lo, w^I_hi]_r overlap. If they do, the generator with one σ_w describes that probe in both respects. If they do not, the real probe is not of the generator's form (a smooth part that returns to 1, times an hourly fluctuation), no single arm describes it, and the report gives both placements and says which statements of the beta-check study rest on which.

## 8. The optional arm

Run only if both hold for run a: (1) Ŵ_a is close to no existing arm by Section 7, and (2) the two placements agree for run a.

Reason for (2): an arm at the measured hour-scale w is the generator's statement about a probe whose information on β comes from that fluctuation. If statistic 3 shows that the real probe carries a different amount, the arm would describe neither the real probe nor an existing question, and its tables would invite a reading the study cannot support. In that case no arm is run, the report says so, and the owner can order one.

If run: two arms in the beta-check harness, arm 10 with truth T0 (β = 0) and arm 11 with truth T2 (β = −0.4576264673839577), made and tabulated as arms 1 and 2 were: ε SD 0.05; N = 300 each; the three ladders at F̂; replicates 0 to 99 also the primary ladder at F− and F+; seed of replicate r of arm k = k·1,000,000 + r; draws in the order a, b, c, S2; the same `tables.py`, with the same Monte Carlo errors (k/N with √(p̂(1 − p̂)/N), the one-sided 95 % bound at k = 0 or N). The SD of w is per run: (ŵ*_a, ŵ*_b, ŵ*_c) rounded to four decimals, because the generator draws w per run and the three probes need not be alike. That is the only change to the harness (one SD of w becomes three); it is shown not to alter the code path by reproducing replicates 0 to 2 of arm 1 byte for byte with (0.1, 0.1, 0.1). Replicates 0 to 19 of both new arms are run twice and compared. N is fixed here. Expected cost, from arms 1 and 2: about one hour of wall time per arm.

## 9. Prediction, written before the files are opened

What the theorist knows of the real probes at this time, all from the repository: the layout and row counts; the ranges of the reading (a 30 to 103, with 67 to 103 before the drop; b 13 to 57; c 34 to 101); the reading at the steepest drop (91.8, 39.8, 64.7); a "small bump at the drop" in the published figure; raw correlations of counts with the reading of 0.48, 0.74, 0.43; Ω_b = 0.105 and Ω_c = 0.066 and t_pH of the record; the spec's 0.5, 0.9, 0; and that β̂ of the second run is negative in every ladder. The theorist has opened no dataset file and has seen no probe value beyond those numbers.

Reasons.
- Hour scale. A dissolved-oxygen reading in a stirred vessel, sampled every 5 min and averaged over an hour, is expected to scatter by well under 1 % from hour to hour about its slow course (unsupported assumption: general knowledge of such probes, no source checked). What Ŵ then picks up is mostly the curvature of the slow course. Mock series of that kind (`design.txt`: invented shapes that fall after the drop to the recorded minimum, with 0.2 % and 1 % noise per sample) give Ŵ between 0.002 and 0.014.
- Information. The reading of run a is recorded as low as 30 and at 91.8 at the drop, and its raw correlation with the counts is positive, so the reading probably falls by a large factor after the drop, where the generator's smooth part sits at 1. In the tail the model's cell source is G·u·(1 − c_μ)·o^β, so a slow change of ln o by about −1 there is variation that the growth parameters can only partly imitate. The same mock series give σ_lin of 0.23 to 0.28 in run a, 0.24 to 0.35 in run b and 0.60 to 0.82 in run c (which has only three or four bins after the drop). These shapes are guesses (speculative).

| # | Statistic | Predicted | Range |
|---|---|---|---|
| Q1 | Ŵ_a | 0.012 | 0.004 to 0.040 |
| Q2 | Ŵ_b; Ŵ_c | 0.015; 0.012 | 0.005 to 0.060; 0.004 to 0.050 |
| Q3 | Placement of run a by Ŵ | at arm 0, or between 0 and 0.03 | not at arm 0.1 and not above |
| Q4 | σ_lin,a | 0.27 | 0.12 to 0.70 |
| Q5 | σ_lin,b; σ_lin,c | 0.30; 0.70 | 0.12 to 0.60; 0.25 to 1.40 |
| Q6 | Agreement of the two placements, run a | they do not agree: σ_lin,a places the probe at a higher w than Ŵ_a does | stated as more likely than not, about two in three |
| Q7 | K_a, K_b, K_c | negative in a and b (mock: −0.5 to −0.8) | weak: at least two of the three differ from the spec's 0.5, 0.9, 0 by more than 0.2 |

A prediction fails if the measured value lies outside its range. Q6 and Q7 are stated as outcomes and fail if the opposite is found.

## 10. What will be concluded for each outcome

For run a, with the thresholds of the coder's validation (the design values are in brackets, for orientation only):

| Outcome | Ŵ_a | Stated |
|---|---|---|
| A | below q05(0.015) [0.011] | By its hour-scale fluctuation the real probe of run a corresponds to the arm w = 0 (arms 7, 9), with arms 6 and 8 as the neighbour. Those arms have the primary ladder only (N = 100). |
| B | from there to below q05(0.03) [0.011 to 0.020] | Between the arms 0 and 0.03; close to neither. Arms 6 to 9 bracket it. Optional arm if Section 8 allows. |
| C | q05(0.03) to q95(0.03) [0.020 to 0.052] | Corresponds to the arm w = 0.03 (arms 6, 8). |
| D | between q95(0.03) and q05(0.1) [0.052 to 0.062] | Between the arms 0.03 and 0.1. Optional arm if Section 8 allows. |
| E | q05(0.1) to q95(0.1) [0.062 to 0.158] | Corresponds to the arm w = 0.1 (arms 1, 2, 3): the merged synthetic choice is of the size of the real hour-scale fluctuation. |
| F | above q95(0.1) [0.158] | Above every arm. Optional arm if Section 8 allows. |

Then, by the agreement of Section 7:

- **Placements agree.** The report quotes the beta-check frequencies of the arm, or of the bracketing arms, or of the new arm, under each truth, as the statement of the generator for a probe like the real one, with the limits of Section 11.
- **Placements do not agree.** The report gives both: the arm by hour-scale fluctuation and the arm by σ_lin,a. It says that the generator's probe is not a description of the real probe; that the SD of β̂_a which the beta-check study attaches to the arm placed by Ŵ does not carry over to the real probe; that the arm placed by σ_lin matches the real probe in the linearised scatter of β̂_a only, and that its other frequencies (rungs earned, the whole pattern, the band of F) were made with a probe of a different kind and are not known for a probe like the real one. No arm is run.

In every outcome the report states the values, the arm, the frequencies under β = 0 and under β = −0.4576264673839577 side by side, and no preference between the truths.

## 11. What the study cannot say, fixed in advance

- Nothing about the real exponent, and nothing about why the probe varies as it does.
- Ŵ and its interval are calibrated on the generator's smooth part and time structure. A real fluctuation with another correlation time is read on the wrong scale (Section 4).
- σ_lin is a first-order property of the probe under a simulator whose model is exactly true and whose noise is 5 % per hour. The real misfit is structured. It is not an error bar for −0.4576.
- The beta-check frequencies were made with synthetic probes. Placing the real probe at an arm does not make the arm's probe the real one. Arms 6 to 9 have the primary ladder only.
- K is the beta-check study's reading of a sentence of the spec that records no definition.
- The truths are fitted values of the same run. All of this is post hoc.
- The probe time column is assumed to share its zero with the photon file (spec A1.3, unsupported assumption); the bins of this study rest on it.

## 12. State of knowledge, to be completed in the report

The report carries a paragraph headed "State of knowledge" listing the files and columns opened, the date, the command, and every number that was looked at: per run the SHA-256, the row count, Ŵ, K, σ_lin, and the placements derived from them. Nothing else of the probe series is looked at.

## Changes

- Change 1, 2026-12-04T01:24:57-05:00, by probe-theorist, on rereading the plan against `theorist/design.txt`, before the plan was announced in the room, before any line of the estimator program existed and before any real file was opened. Four corrections; no definition of Ŵ, K or σ_lin and no prediction changes.
  1. Section 6, check 4 (recovery). The bounds as written sit within 2 % of the design values in two cells (median 0.0236 against 1.6·w = 0.024 in run b at 0.015; 5 % point 0.1104 against 0.55·w = 0.110 in run c at 0.2), so sampling error at N = 2,000 could fail a correct program. The bounds are: the median of Ŵ between 0.95·w and 1.7·w, and the 5 % to 95 % range inside 0.5·w to 2.6·w. The sentence of Section 4 on the scatter should read: about −45 % to +65 % (5 % to 95 %, relative to the median), widest in run c.
  2. Section 6, check 5, and the intervals of Section 7. The 95 % point of σ_lin is not monotone between w = 0 and 0.015 (design, run a: 1.811 at 0, 1.913 at 0.015), because some probes at a small w give less information than the probe at w = 0. Check 5 is therefore: the medians are monotone in w (rising for Ŵ, falling for σ_lin). The intervals of both statistics are defined without monotonicity: [w_lo, w_hi] is the smallest and the largest w in [0, 0.2] at which q05_r(w) ≤ value ≤ q95_r(w) on the straight-line curves; if there is no such w, the report says on which side the value lies. ŵ* and ŵ^I are the smallest w at which the median curve equals the value.
  3. Section 3, layout check. The fits and the reference use sample k = 12 as well (t = 1 h): every p_k with 12 ≤ k ≤ 12·(H_r + 1) must be finite and positive.
  4. Section 6, check 6. The synthetic file is written with p in full precision (17 significant digits), so that Ŵ can be required to be equal exactly.
