# PLAN: synthetic check of the negative oxygen exponent

**post hoc: chosen after the second run's output was seen.** This study changes no registered verdict. It runs on synthetic series only. The simulator is a hypothesis, not evidence.

Written by beta-theorist on 2026-12-03T22:09:55-05:00, before any study run exists. At this time the scratch directory holds the coder's harness (built, one timing replicate at the merged recovery truth, wall and CPU time only) and the theorist's linearised calculation (`theorist/`). No replicate at a study truth has been run. Later changes are appended at the end with their reason and date; nothing above the line "Changes" is edited.

## 1. What is asked

The second real-data run (record: `second-run/results/2026-12-03-second-run/run.stdout`, commit dc04f51) gave, for the L2 calibration fit on run a, β̂ = −0.4576264673839577 (T9 (iv) fail). β̂ of L2 is negative in all three ladders (−0.4576, −0.4308, −0.0973) and in the primary ladder at F− and F+ (−0.1389, −0.8863). L2 does not earn its place in the primary ladder and does in both secondary ladders. The fall of χ² on run a from L1 to L2 is 5.0951.

The study asks how often each of two synthetic truths, β = 0 and β = −0.4576, gives these outcomes under the repository's generator and the registered fits. It can say nothing else. In particular it does not say whether the real exponent is zero.

## 2. Generator and fits

- Code: the merged code at dc04f51, copied byte for byte into the harness, with two added lines that dispatch to a study module. The diff against the commit is printed with the output.
- Cell runs: `record` of `src/main.rs` (Section 9 item 6, A2.10), at the real lengths 85,043 (a), 71,170 (b) and 62,142 (c) rows. Counts are Poisson draws with mean C(t_j)·(1 + ε_i); ε is AR(1) per 1 h bin, SD 0.05, neighbour correlation e⁻¹. The probe is synthetic: (1 − d·u·φ)·(1 + w_i), w AR(1) per 1 h bin with SD 0.1, d = 0.3, 0.7, 0.4 for a, b, c (the depths of the merged recovery check, which the code calls arbitrary). The sensitivity arms need the SD of ε and of w as arguments; the harness uses a copy of `record` with those two arguments and tests that at (0.05, 0.1) it returns exactly what `record` returns.
- S2: 63,408 rows, Poisson draws with mean [F + A_S2·ℓ(t_j)]·(1 + ε_i), ε AR(1) per 1 h bin with SD 0.0057. That SD is the fractional RMS of the real S2 fit, taken as the size of the scatter; it is a study choice. The 5 % of Section 9 item 6 is not used for S2: the real S2 residuals are at 0.57 %, and at 5 % the S2 fit gives R near 0.05, forms no band of F in about half the replicates and raises s (coder's timing try).
- Fits, per replicate, as `driver::run` makes them: `calibrate_s2` on the synthetic S2 (F, T_e, t₀, s, R); `data::bin`/`grid` on each run with its probe; `f_band`; `ladders(series, xs)`; `Ladder::check` on each ladder; `t9` on the primary ladder. All fits exact. If the S2 fit is not converged, no ladder is made and the replicate is counted as such. If no band is formed, the ladders at F̂ are made and the replicate is counted as such. A failed `check` is recorded and counted; it does not stop the study.
- No real data file is opened. The numbers taken from the real run are those printed in its record and listed below.

## 3. Truths (all from `run.stdout` of the second run)

Fixed in every arm: F = 76.87937116815307 cps, A_S2 = 76.48772084640001 cps, T_e = 9.637668169384948 h, t₀ = 0.

| Truth | μ₀ (h⁻¹) | κ | c_μ | β | A, G (cps), t_½ (h): a | b | c |
|---|---|---|---|---|---|---|---|
| T0: L1 row of the primary ladder | 0.2996 | 0.0687 | 0.9771 | 0 | 18.6933, 1545.0255, 9.9968 | 57.2064, 2030.5179, 10.3512 | 504.0382, 1919.5976, 10.5894 |
| T2: L2 row of the primary ladder | 0.3225 | 0.0769 | 0.9864 | −0.4576 | 51.1847, 1477.5007, 10.1771 | 74.4753, 2266.0894, 10.5207 | 543.3741, 1722.5312, 10.7351 |
| T0β: T0 with only β changed | 0.2996 | 0.0687 | 0.9771 | −0.4576 | as T0 | as T0 | as T0 |

The record prints the shapes to four decimals; those are the truths. A negative β needs no change to the generator or the model: β enters as exp(β·ln o), and the fit domain leaves β unbounded (Section 2.3, A1.5). The real L2 values were fitted with the real probe, which this study does not have; with the synthetic probe they do not describe the same curve. T0β is there to show how much that choice matters.

## 4. Arms, replicates, seeds

| Arm | Truth | SD of ε, cell runs | SD of w (probe) | Ladders | N |
|---|---|---|---|---|---|
| 1 A0 | T0 | 0.05 | 0.1 | primary and both secondary at F̂; replicates 0–99 also the primary at F− and F+ | 300 |
| 2 B0 | T2 | 0.05 | 0.1 | as arm 1 | 300 |
| 3 B1 | T0β | 0.05 | 0.1 | primary at F̂ only | 100 |
| 4 A-s02 | T0 | 0.02 | 0.1 | primary at F̂ only | 100 |
| 5 A-s08 | T0 | 0.08 | 0.1 | primary at F̂ only | 100 |
| 6 A-o03 | T0 | 0.05 | 0.03 | primary at F̂ only | 100 |
| 7 A-o00 | T0 | 0.05 | 0 | primary at F̂ only | 100 |
| 8 B-o03 | T2 | 0.05 | 0.03 | primary at F̂ only | 100 |
| 9 B-o00 | T2 | 0.05 | 0 | primary at F̂ only | 100 |

- "Primary at F̂ only" is the call `ladder(runs, x, ["a","b","c"], true)` that `ladders` makes for the primary ladder; the secondary and band ladders are left out to save time. The fit's s stays what the S2 calibration gives (0.05 unless R is above it) in every arm: arms 4 and 5 change the noise in the data, not the weights.
- With w at SD 0 the probe is a function of the growth curve alone. That is the far end of "not independent of growth" which this generator can make. Arms 6 to 9 bracket the question of the spec (A5.11: "A real probe with less independent variation gives a higher threshold").
- Seeds: replicate r of arm k uses `StdRng::seed_from_u64(k·1_000_000 + r)`, r from 0. Draw order in a replicate: run a, run b, run c, then S2. No other random number is drawn. Timing runs must not use these seeds at these truths.
- N is fixed here and is not changed after any result is seen. Arms run in the order 1, 2, 3 to 9. If the machine time runs out, the report says which arms are missing; no arm is cut short at a point chosen after looking at results.
- Cost, from the coder's timing (223 CPU-s for five ladders, about 135 for three and 47 for one, if cost scales with ladders): about 131,000 CPU-s, a little over 2 h on 16 CPUs. The wall time is reported.
- Reproducibility: every replicate depends only on (arm, replicate). The second run repeats replicates 0–19 of every arm (180 replicates) from the recorded command, and its lines must equal the same lines of the first run byte for byte. A second run of all 1300 replicates would double the machine time; if the owner wants it, it is one more command.

## 5. Output of the harness

One line per replicate in a tab-separated file, numbers in full precision: arm, replicate, seed; F̂, T̂_e, t̂₀, s, R, S2 converged, band row, F−, F+; for each ladder made (a, b, c at F̂; a at F−, a at F+): whether L1 earns and whether the third rung earns (yes, no, not computable), the name of the third rung and its β̂, the calibration χ² of the three rungs, the held-out sums, the number of fits not converged, the result of `check`; for the primary ladder at F̂ also the four verdicts of T9 as `t9` forms them and the β̂ that (iv) reads; per run the collinearity number of Section 6. The tables are made from this file by a separate small script, so that every number in the report can be recomputed.

## 6. Statistics

OBS = −0.4576264673839577. Unless said otherwise the denominator is all N replicates of the arm; a replicate with no value does not meet the condition, and the number of such replicates is shown beside each table.

**β̂_a** is the β that T9 (iv) reads on the primary ladder at F̂: β of the L2 calibration fit on run a when L1 earns its place, and β of the fit made for (iv) alone when it does not. It is taken at the reported end whatever the convergence mark; the verdict of (iv) is tabulated separately. **β̂_b, β̂_c** are β of the L2 calibration fit of the secondary ladders (they exist only where L1 earns its place there).

Question 1 (arm 1) and its counterpart for question 3 (arm 2); also arms 3 to 9 for question 4:
- S1: mean, SD, minimum, maximum and the 1, 5, 25, 50, 75, 95, 99 % points of β̂_a.
- S2: frequency of β̂_a ≤ OBS.
- S3: frequency of |β̂_a| ≥ |OBS|.
- S4: frequency of β̂_a < 0.
- S5: frequencies of the verdict of T9 (iv): pass, fail, not computable.
- S6: frequency that the fall of χ² on run a from L1 to L2 is at least 5.0951 (L1 having earned its place).

Question 2 (arm 1) and its counterpart (arm 2):
- S7: frequency that L1 earns its place, in each of the three ladders.
- S8: frequency that L2 earns its place (L1 having earned its) in the primary ladder; in the ladder calibrated on b; on c. Arms 3 to 9: primary only.
- S9: frequency that L2 earns its place in exactly one secondary ladder; in both.
- S10: frequency that β̂_a, β̂_b and β̂_c are all negative (L1 having earned its place in all three).
- S11, the whole observed pattern: L1 earns its place in all three ladders, L2 does not in the primary, L2 does in both secondary, and β̂_a, β̂_b, β̂_c are all negative.
- S12: S11 and β̂_a ≤ OBS.

Question 3: S1 to S12 for arm 2 beside arm 1, and the ratios arm 2 : arm 1 for S2, S6 and S11. Where a count is 0 the ratio is not formed and the bound is given.

Question 4:
- S1 to S6 and S8 (primary) for arms 3 to 9, beside arms 1 and 2.
- Band of F, replicates 0–99 of arms 1 and 2: SD of F̂ (all 300); how often each row of the band table is taken; S13: frequency that β̂ on the primary ladder is negative at F̂, at F− and at F+ (as in the record); S14: mean and SD of β̂(F+) − β̂(F−), and the frequency that it is at most −0.7474 (the record: −0.8863 − (−0.1389)); both also for the replicates in row 0.01 alone, the row of the record.
- Collinearity of the synthetic probe: per run, over the kept 1 h bins, the correlation of u_i with u_i·z_i, with u_i the true u at the bin centre and z_i the bin mean of the probe reading minus its mean over those bins, divided by its SD over them. Reported as median and 10–90 % range per run and arm. This is the theorist's reading of "correlation of N with N·z" (Section 4.2: about 0.5, 0.9 and 0 for the real runs a, b, c). The spec does not record the definition, so the two sets of numbers may not be comparable, and the report says so. No prediction is made for it.

Monte Carlo error: each frequency p̂ = k/N is given with SE = √(p̂(1 − p̂)/N). For k = 0 or k = N the one-sided 95 % bound 1 − 0.05^(1/N) is given instead (1.0 % at N = 300, 3.0 % at N = 100). The SE is at most 2.9 points at N = 300 and 5 points at N = 100. A mean is given with SD/√N.

## 7. Predictions

Reason for all of them: the linearised calculation in `theorist/` (`lin.js`, `lin.txt`, `lin2.js`, `lin2.txt`), written and run before this plan. It expands every model to first order about the truth, takes Gaussian noise with the generator's covariance, and replaces each fit by one weighted linear solve. It draws no counts with the repository's generator and makes no fit with the merged code. It ignores the bounds (c_μ ≤ 1 with truths at 0.977 and 0.986, κ ≥ 10⁻³, A ≥ 0), the S2 calibration, convergence marks, listed ends and all non-linearity. Each prediction is its value, widened by judgment for what it ignores. A prediction fails if the study's value lies outside the stated range. Where the reason is different it is given.

What the calculation says in words: with this synthetic probe β is fixed almost entirely by the independent fluctuation w (SD 0.1 per hour) against the 5 % systematic, over the ten or so bins where the cell source dominates. That gives SD(β̂_a) ≈ 0.27. Without w, β rests on the curvature of (1 − d·u·φ)^β alone, which the growth parameters imitate, and the SD is about 1.8.

Arm 1, A0 (β = 0), N = 300:

| # | Statistic | Linearised value | Predicted range |
|---|---|---|---|
| P1 | SD of β̂_a; median of β̂_a | 0.263; 0.006 | 0.22 to 0.36; −0.06 to 0.06 |
| P2 | S2: β̂_a ≤ OBS | 4.4 % | 2 to 9 % |
| P3 | S3: \|β̂_a\| ≥ \|OBS\| | 7.8 % | 4 to 16 % |
| P4 | S4: β̂_a < 0 | 50 % | 42 to 58 % |
| P5 | S5: (iv) fail; not computable | about 50 %; not calculated | fail 35 to 58 %; not computable 0 to 15 % |
| P6 | S6: fall on run a ≥ 5.0951 | 1.9 % | 0.5 to 6 % |
| P7 | S7: L1 earns, each ladder | not calculated (the L1 fall in the record is 956 to 2765) | at least 98 % in each |
| P8 | S8: L2 earns: primary; cal. b; cal. c | 0.7 %; 1.1 %; 2.2 % | 0 to 3 %; 0 to 4 %; 0 to 5 % |
| P9 | S9: exactly one secondary; both | 3.1 %; 0.1 % | 1 to 7 %; 0 to 1 % |
| P10 | S10: all three negative | 12.6 % | 8 to 18 % |
| P11 | S11: the whole pattern; S12 | 0.0 % (0 of 1500) | 0 to 2 of 300; 0 of 300 |

Reason beside the calculation for P8: under β = 0 the fall of a held-out χ² from L1 to L2 is at most z², with z a standard normal of that run, so a summed fall of 9 with a fall in each run needs two aligned 2-SD accidents. The merged recovery check and A5.11 agree (0 of 16, 0 of 80).

Arm 2, B0 (β = −0.4576), N = 300:

| # | Statistic | Linearised value | Predicted range |
|---|---|---|---|
| P12 | SD of β̂_a; median | 0.294; −0.459 | 0.24 to 0.40; −0.53 to −0.39 |
| P13 | S2: β̂_a ≤ OBS | 50 % | 42 to 58 % |
| P14 | S3 | 50.3 % | 43 to 60 % |
| P15 | S4: β̂_a < 0 | 95 % | 88 to 98 % |
| P16 | S5: (iv) fail; not computable | about 95 % less the not computable | fail 75 to 98 %; not computable 0 to 15 % |
| P17 | S6: fall on run a ≥ 5.0951 | 25 % | 16 to 36 % |
| P18 | S8: L2 earns: primary; cal. b; cal. c | 43 %; 45 %; 38 % | 28 to 55 %; 30 to 58 %; 22 to 50 % |
| P19 | S9: exactly one secondary; both | 37 %; 23 % | 26 to 48 %; 12 to 33 % |
| P20 | S10: all three negative | 84 % | 74 to 91 % |
| P21 | S11: the whole pattern; S12 | 6.5 %; not calculated | 3 to 11 %; 1 to 7 % |
| P22 | Ratio arm 2 : arm 1 for S2 | 11 | 5 to 25 |
| P23 | Ratio for S11 | not formed (0 expected in arm 1) | arm 1 gives 0 to 2 of 300, arm 2 gives 9 to 33 of 300 |

A5.11 gives a check on P18: at β = 0.5 with the merged probe, L2 earned its place in 10 of 30 ladders at 5 %.

Arms 3 to 9, N = 100 each:

| # | Arm | SD of β̂_a (linearised; range) | S2: β̂_a ≤ OBS | S3 | S8, primary |
|---|---|---|---|---|---|
| P24 | 3 B1 | 0.258; 0.21 to 0.36 | 49 %; 37 to 61 % | 49 %; 37 to 62 % | 48 %; 30 to 62 % |
| P25 | 4 A-s02 | 0.105; 0.08 to 0.15 | 0.1 %; 0 to 2 of 100 | 0.1 %; 0 to 2 of 100 | 0 %; 0 to 2 of 100 |
| P26 | 5 A-s08 | 0.417; 0.33 to 0.58 | 12.7 %; 5 to 22 % | 24.9 %; 14 to 38 % | 4.1 %; 0 to 10 % |
| P27 | 6 A-o03 | 0.83; 0.6 to 1.3 | 27.6 %; 16 to 40 % | 53.5 %; 38 to 68 % | 1.1 %; 0 to 5 % |
| P28 | 7 A-o00 | 1.79; 1.0 to 3.5 | 40 %; 26 to 53 % | 80 %; 60 to 92 % | 0.9 %; 0 to 5 % |
| P29 | 8 B-o03 | 0.93; 0.6 to 1.4 | 49.5 %; 36 to 63 % | 65 %; 48 to 80 % | 12 %; 3 to 24 % |
| P30 | 9 B-o00 | 1.89; 1.0 to 3.5 | 51 %; 36 to 65 % | 81 %; 62 to 93 % | 6.6 %; 0 to 16 % |

Arms 7 and 9 are where the linear calculation is least to be trusted: |β̂| of 2 or 3 is far outside a first-order expansion, the bound c_μ ≤ 1 will be met, and fits may end not converged. Their ranges are wide for that reason.

Band of F, replicates 0–99 of arms 1 and 2, and S2 (all 300 of each):

| # | Statistic | Linearised value | Predicted range |
|---|---|---|---|
| P31 | SD of F̂ | 1.6 cps with t₀ held on its bound, 3.1 cps with t₀ free | 1.5 to 6 cps |
| P32 | Band row | R about 0.005 expected, so both rows 0.005 and 0.01 occur | row 0.01 in 25 to 75 %; row 0.02 or above in 0 to 2 % |
| P33 | S13, arm 1; arm 2 | not calculated; β̂ at the three F share their noise | 30 to 55 %; 75 to 97 % |
| P34 | S14, arm 1: mean of β̂(F+) − β̂(F−); frequency ≤ −0.7474 | slope −0.0001 per cps, so about 0 | mean −0.20 to 0.20; 0 to 6 % |
| P35 | S14, arm 2: mean; frequency ≤ −0.7474 | slope −0.0031 per cps: −0.26 in row 0.01, −0.12 in row 0.005 | mean −0.45 to −0.05; 0 to 25 % |

P34 and P35 are weak: F± lie 19 or 42 cps from F̂, far beyond a first-order step, and at F+ the fit must meet c_μ = 1 and A = 0, as the real fit did. The record's own slope is about −0.009 per cps. If the synthetic slope under either truth is far smaller than that, the report says so plainly: the generator then does not reproduce how the real β̂ moves with F, whatever the truth.

## 8. What the study cannot say, fixed in advance

- Nothing about the real exponent. Each frequency is a statement about one truth under this generator.
- Nothing about the real probe. Its columns are not available. The scatter of β̂ in this generator is set almost wholly by one synthetic choice, the SD of w, which the code calls arbitrary. Arms 6 to 9 show the scatter rising about sevenfold between w at 0.1 and w at 0. Where the real probe lies in that bracket is not known, and the collinearity number of Section 6 may not be the spec-coder's.
- The generator has the model exactly true. The real held-out χ² values are 28 to 175 on 16 to 22 bins, several times what noise at s = 0.05 gives, so the real misfit is structured. Under the generator a fall of 9 is large against a held-out χ² near the number of bins; in the real run falls of 10 and 17 stand against sums of 280 and 168. The frequencies of "earns its place" therefore do not carry over to the real runs, in either direction.
- A ratio of two frequencies is not a probability that either truth holds.
- The truths are fitted values of the same run whose outcome is being compared, read to four decimals; this is a check of self-consistency, post hoc, and not a test.

## Changes

- Change 1, 2026-12-03T22:12:58-05:00, by beta-theorist, on reading the coder's `study.rs` and before any output line of any arm was read by the theorist (arm 1 was running; arms 2, 3, 8 and 9 had not started). In truths T2 and T0β the harness sets β to the full recorded value −0.4576264673839577, not to its four-decimal rounding −0.4576 as Section 3 says. The harness stands and the plan follows it. Reason: the run had started, the difference is 2.6×10⁻⁵ (about one ten-thousandth of the predicted SD of β̂_a), and a rebuild would have put two binaries behind one output. No prediction changes. The other shape parameters and the nuisances are the four-decimal values of Section 3, as planned.
