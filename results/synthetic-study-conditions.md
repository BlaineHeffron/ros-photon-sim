# Conditions of the synthetic studies behind Amendments 4 and 5

This file gives the conditions of the two synthetic studies that `docs/model-spec.md` says were held with the unpublished record of the first real-data run (Amendment 7, A7.3). The studies are the search study behind Amendment 4 (A4.5 to A4.7) and the identifiability study behind Amendment 5 with its check run. Both used synthetic series only.

The study code, its outputs and its reports are held in the local scratch directory of each study and are not published. The values below are copied from the study code and from the queue files that list the commands that were run; where a report differs from the code, the code's value is given and the difference is noted. No study code, raw output or report prose is copied here. Nothing here is a result: the figures the specification quotes stand in Amendments 4 and 5, and this file only says which of them rest on which condition.

**Which number of the first run each condition was chosen from.** No source records a printed number or line of [`results/2026-12-02-first-run/run.stdout`](2026-12-02-first-run/run.stdout) from which any condition below was chosen. The report of the search study states that the second environment and its truths were chosen after the first run's output was read, "as round values covering the regime it shows". The report of the identifiability study and its reviewer's predictions file state three conditions taken from the first-run record and say that no number from it was copied. For every condition below, the line of `run.stdout` is therefore "not recorded", and the reason for each value is "reason not recorded" unless a reason is given.

Notation: (κ, c_μ, β) is a cell truth; F, A, T_e, t₀ are the S2 parameters (Section 2.3); A, G, t_½ are the nuisances of a cell run and d the depth of its synthetic oxygen dip (Section 4.3); μ₀ is in h⁻¹, T_e, t₀ and t_½ in h, F, A and G in cps. "Scatter" is the standard deviation of the multiplicative draw per 1 h bin.

## 1. The second environment (E2)

Chosen after the output of the first run had been read (Amendment 4). Line of `run.stdout`: not recorded. Reason: not recorded beyond the search study report's "round values covering the regime it shows".

- **Fixed:** F = 80, T_e = 10, t₀ = 0.001, s = 0.05; μ₀ = 0.3.
- **Runs a, b, c** (A, G, t_½, d): (20, 1500, 10.0, 0.3), (60, 2000, 10.3, 0.7), (500, 2000, 10.6, 0.4).
- **S2 truth of E2 in the identifiability study** (T_e, t₀, F, A): (10, 0.001, 80, 150), named E2-S2 there.

The same values appear in the separate code of the second author of Amendment 4 (writer's independent reference).

## 2. The search study behind Amendment 4

Seed 1; 72,000 rows per run; cells at scatter 0.05; each replicate gives three ladders, one per calibration run.

### 2.1 Chosen after the output of the first run had been read

**The five truths of E2** (κ, c_μ, β), with replicates and ladders as run:

| truth | replicates | ladders |
|---|---|---|
| (0.1, 1, 0) | 2 | 6 |
| (0.1, 0.97, 0.5) | 3 | 9 |
| (0.15, 0.97, −0.4) | 2 | 6 |
| (0.07, 1, 1) | 2 | 6 |
| (0.1, 0.8, 0) | 2 | 6 |

33 ladders in all. Line of `run.stdout`: not recorded. Reason: as for E2 (Section 1).

**Development series of the polish (A4.5).** Amendment 4 says the settings were fixed on two series, "one series from the merged test environment and one from the part chosen after the first run's output was read". The report says one E1 and one E2 series; which E2 truth and replicate is not recorded.

**Figures of Amendment 4 pooled over the E2 truths or resting on them.** Amendment 4 says its figures are pooled over all series. These include E2:
- "The study behind A4.5 to A4.7": 99 ladders on 14 truths; 396 and 792 fits; the reference (P ≤ 10⁻⁶ in 370 of 396; 41 weak, 17, 23 and 1).
- The second reference: "154 of the 156 fits both covered", largest 1.5 × 10⁻⁵. Its five truths are E1 (0.05, 1, 0), (0.5, 0, 0.5), (0.5, 0.9, 0) and E2 (0.1, 0.97, 0.5), (0.1, 1, 0).
- The table "Search error" and the held-out figures after it (3 of 792, 17.2; 0 of 528; 0 of 792; Gauss–Newton alone 5 of 99, 706, 9 of 792; 72 of 105 and 34 of 291).
- The table "Decisions" (11, 3, 9; 19 in 18 fits) and "Against the margins of T9" (14, 8, 23, 13, 194, 136; 0 and 3 of 66, 0.21, 3.1; 0.35, 0.81; 23, 8, 1.7, 0.08, 0.07, 0.34).
- "Cause": 1,188 ends, 716, 472, 359, 37, 76. Of the three stalled fits examined, one is at E2 (0.1, 1, 0), per the file names of the outputs.
- "What is not search error": κ to infinity "in 23 of 396 references".
- A4.5: "6 of 264 calibration fits", 21, 85; the settings, fixed on the development series above; "3,960 distinct ends", 2,592, μ₀ 0.030.
- A4.7: the error of the fall (4.5·√ε, 50·√ε, 0.005 in 212 cases, 0.05, 1.6, 5); the table of the standard; 84, 83 of 99; 11 marked; the largest error of a held-out fit that passed, 9 × 10⁻⁸; the agreement of ends (8 × 10⁻⁶, 1.1 × 10⁻⁵, 5 × 10⁻⁵, 2 × 10⁻⁴); 371 and 323 of 396.
- "Cost": the polish ×1.3 in calibration fits and ×1.06 in held-out fits, the first version ×3.0 at the median and ×14 at worst (on its 66 ladders), counted in χ² evaluations in the grid of the study; "about 50 s" is scaled from those counts. The 39.0 s and 36.8 s were measured at the truth of the merged tests and do not rest on E2.
- "Limits of the study": "6 or 9 ladders per truth".

**Not named in Amendment 4: the truths of its heavy reference for S2, T1 and T7** ("Outside this amendment"), in the writer's code, 3 replicates each, seed 1:
- S2 and T1, nine truths (F, A, T_e, t₀, scatter): (100, 150, 2, 0.25, 0), (100, 150, 2, 0.25, 0.05), (100, 150, 2, 0, 0), (100, 150, 2, 0, 0.05), (100, 150, 8, 0, 0.02), (100, 150, 0.5, 0.25, 0.02), (100, 150, 8, 1, 0.05), (80, 80, 10, 0.001, 0.05), (80, 80, 10, 0, 0). The eighth has the F, T_e and t₀ of E2; the ninth has its F and T_e, with t₀ = 0.
- T7, power law (A, t_s in s, p): (1000, 2, 0.8), (5000, 0.5, 1.2), (300, 50, 2), (2000, 0.1, 0.5), (1000, 1000, 5), (500, 0.001, 0.3), (3000, 10, 1.5), (800, 10⁴, 20); exponential (A, τ in s): (1000, 30), (3000, 150), (500, 5). The truth (500, 0.001, 0.3) gave no fit in any replicate: its output lines read "no jump". The other ten truths give the 30 power-law and 30 exponential fits of Amendment 4.
- Whether these were chosen from the output of the first run is not recorded. Amendment 4 says that every truth of its study was chosen after the first results had been seen. Figures resting on them: every figure of "Outside this amendment" (25, 26 of 27; 0.32; 0.05 cps; 27, 27, 30, 30 fits; 139 of 141; 10 of 12, 2 of 6, 1 of 9; 48 cps; 1.6 cps).

### 2.2 Public conditions, already named in Amendment 4

- The merged test environment: F = 100, T_e = 2, t₀ = 0.25, s = 0.05, μ₀ = 0.4, with the nine truths of Amendment 4, "Series".
- The truths other than the registered recovery truth "were chosen during the review of the first version, also after the first results had been seen" (Amendment 4).
- "What is not search error", the sawtooth at κ → 0 "(one series)": the output file of that examination carries E1 (0.05, 1, 0) in its name and holds κ = 5 × 10⁻², 10⁻², 10⁻³, 10⁻⁴, 10⁻⁶ and 0. Which replicate and calibration run: not recorded. The command is in no queue file.
- Row A4.5, alternatives (ii) and (iii), "(one truth)": E1 (0.05, 1, 0). The report of the search study says both were scored "at one truth, E1 (0.05, 1, 0)", (ii) on 27 fits and (iii) on 18, against the second author's reference. The second author's code for (iii) generates from the merged test environment at κ = 0.05, c_μ = 1, β = 0, and its output file name agrees. These figures do not rest on E2.

## 3. The identifiability study and check run behind Amendment 5

Seeds 1 + replicate. Scatter levels 0, 0.5, 1, 2 and 5 %.

### 3.1 Chosen after the output of the first run had been read

**(a) E2 and its truths.** E2 is the environment of Section 1; the identifiability study names it as chosen by the search study after the record was read. As run:

| part | E2 condition | replicates | where |
|---|---|---|---|
| S2, study (Q1) | E2-S2 at 0, 0.5, 1, 2, 5 %; arms at 1 % and 5 % with independent bins, with t₀ fixed, with T_e fixed; 8, 32 and 64 kept bins at 1 % | 40 each | 14 of the 88 conditions |
| S2, check run (S) | E2-S2 at 0, 0.5, 1, 2, 5 % | 40 each | 5 of 30 conditions |
| ladders, study grid (Q4/Q7) | (0.1, 1, 0) and (0.1, 0.97, 0), cells at 5 % | 30 each | 2 of 21 truths |
| ladders, check run (L) | (0.1, 1, 0) and (0.1, 0.97, 0), cells at 5 % | 30 each | 2 of 21 truths |
| κ floor (Q5) | κ ∈ {0.02, 0.05, 0.1} × c_μ ∈ {0.9, 1}, β = 0, cells at 5 % and 1 % | 30 each | all 12 conditions |
| sawtooth profiles (Q5) | (0.05, 1, 0), cells at 5 %, seed 1, replicate 0: the fine profile at κ = 0, 10⁻⁶, 10⁻⁵, 3 × 10⁻⁵, 10⁻⁴, 3 × 10⁻⁴, 10⁻³, 10⁻²; off-optimum profiles 120 s from the optimum at κ = 0, with the other parameters refitted and fixed. A coarse profile at κ = 0, 10⁻⁶, 10⁻⁵, 10⁻⁴, 10⁻³, 10⁻² is marked superseded in the study's rerun notes | 1 | 1 of 2 series |
| chains, study (Q2/Q3) and band check run (B) | (0.1, 1, 0) and (0.1, 0.8, 0), each at 7 conditions: cells and S2 at 0, 0.5, 1, 2, 5 %; cells at 5 % with S2 at 0.5 % and at 1 % | 30 each | 14 of 28 conditions |
| T11 (study) | (0.1, 1, 0) and (0.1, 0.8, 0) at 0, 0.5, 1, 2, 5 % | 30 each | 10 of 22 conditions |

**(b) The crossed arm.** The report of the identifiability study gives as the condition taken from the first-run record "that the S2 residual level and the cell-run residual level differ, hence a crossed arm with cells at 5 % and S2 at 0.5 or 1 %". As run: cells at 5 % with S2 at 0.5 % and at 1 %, for each of the four chain truths E1 (0.5, 0.9, 0), E1 (0.5, 0.9, 1), E2 (0.1, 1, 0) and E2 (0.1, 0.8, 0), 30 replicates each: 8 of the 28 conditions of the chains and of (B). Line of `run.stdout`: not recorded. The values 0.5 % and 1 % are two of the five scatter levels of the study; reason for choosing them not recorded.

**(c) T7 truths with t_s far below 1 s.** Report: "T7 truths whose scale t_s is far below 1 s". The predictions file states the condition as "the scale that runs away is t_s to 0 with A growing". The power-law truths of the code below 1 s have t_s = 0.01 s and t_s = 0.5 s, each at p = 0.6, 1, 1.3, 1.7, 2, at the five levels, 40 fits each, in two forms: `pl`, the net rate 3000·(1 + t/t_s)^(−p), and `pl1`, the same rescaled to a net rate of 3000 cps at t = 1 s. Amendment 5 names t_s = 0.5 s and 5 s in (T7) and does not name t_s = 0.01 s. Which of these the condition refers to is not recorded. Line of `run.stdout`: not recorded.

**(d) A T7 arm whose late level does not return to B.** The late level is 300·(1 + d) cps against a baseline of 300 cps before the jump. As run, 40 fits each:
- d = −0.3, −0.1, 0.1, 0.3 on the truths `pl` (t_s 0.5 s, p 1.0), `pl` (t_s 5 s, p 1.7) and exponential (τ 50 s), at the five levels;
- d = −0.05, −0.02, 0.02, 0.05 on `pl` (t_s 0.5 s, p 1.0) and `pl` (t_s 5 s, p 1.7), at 0 and 5 %.

The predictions file lists d = −0.3, −0.1, 0.1, 0.3 only; the second set was run later (queue of the third T7 batch). Line of `run.stdout`: not recorded.

The common T7 levels, in the code: 600 rows; 300 cps before the jump at row 50; after it, the late level plus 3000 cps times the decay shape (1 at t = 0 for `pl` and the exponentials); scatter independent per logarithmic bin of T7.

**Figures of Amendment 5 pooled over these conditions or resting on them.**
- **A5.2:** "up to 3 of 40 fits per condition" and "up to 42 cps" (the condition named, Sc at 2 %, is public); "453 of 1,200", "in 2"; "367 of the 453"; the end "0.057 below a neighbour" (truth not stated in the specification). Pooled over the six S2 truths, E2-S2 included.
- **A5.3:** "47 of 1,200", "12"; "35 of them". Pooled, E2-S2 included.
- **A5.4:** "the steps are up to 3.8 × 10⁻⁴ at κ = 0 and up to 5.5 × 10⁻⁴ at κ = 10⁻⁶, and at most 6.7 × 10⁻⁶ from κ = 10⁻⁵ up (two series)": one of the two series is E2 (0.05, 1, 0). "no part of T9 changed in 360 ladders of the study": the 360 are the twelve E2 conditions of the κ floor arm. "or in the 630 of the check run": (L), E2 truths included.
- **A5.5:** "all 238 fits with κ̂ above 1000 in the grid of the study"; 151, 14. Pooled over the grid, E2 truths included.
- **A5.7:** "Of 276 within 9 of the best, 136 lay within 1"; 37, 5, 3. Pooled over the grid, E2 truths included.
- **"The study and the check run":** "the 138 searched ends", 0.022. Pooled over (L) and (B).
- **(S):** "1 of 1,200", 7.3 × 10⁻⁵; "at most 0.02 cps in all 1,200"; "agrees to the third decimal in every condition"; "381 of 1,200"; "42, 70, 94, 114 and 133 of 240", "2, 0, 0, 0 and 0", "745 of 747"; the column "of 1,200" of the table (47, 12); "Rule (a) failed in 1 fit of 1,200"; the 35 fits and their bounds; the 12 fits, 4 and 8; "No fit that passes is more than 10⁻⁶ above the reference". All pooled, E2-S2 included.
- **(L):** the table (507 … 0); "207 fits were made and 176 accepted", −0.136, 8.3 × 10⁻⁶, 105, 14, 31, 24, 7; "112 ladders", 111, one; "182 of 630", 9 parts. Pooled, the two E2 truths included.
- **(B):** "28 conditions × 30 replicates, 840 chains"; "830 of 840", "818 of 830"; "the synthetic chain fails T5 in every replicate". Pooled over the E2 conditions and the crossed arms. The public results are for five conditions of each public truth: the two crossed-arm conditions of each public truth are among "the other conditions" of the specification.
- **(T7):** "236 configurations", "9,440 fits", "472,000": pooled over the truths of (c) and the offsets of (d). "in 22 of 3,000": of these 3,000 fits, 2,000 are at t_s = 0.5 s (1,000 `pl`, 1,000 `pl1`), one of the two values that (c) may cover, and 1,000 are `pl` at t_s = 5 s (Section 3.2). In the code, 236 = 170 + 50 configurations of the first two T7 batches plus the 16 offset configurations at d = ±0.05, ±0.02. "10,000 of 472,000" rests on arm (d): in the check run's T7 table every changed verdict falls in configurations of the exponential truth (τ 50 s) with d = −0.3.
- **A5.11, "T9 (iv) when β is 0":** "passed in 8 to 19 of 30 at every truth and level of the study with β = 0": the chains of the study with β = 0 are E1 (0.5, 0.9, 0) and the two E2 truths, crossed arms included (see "Could not be confirmed"). "At β = 1 it passed in 210 of 210": 210 = 7 conditions × 30 of E1 (0.5, 0.9, 1), the two crossed-arm conditions among them.
- **A5.11, "Two minima":** "There were 276 such minima in all; 136 lay within 1 of the best, 35 within 0.1 and 7 within 0.01". Pooled over the grid, E2 truths included.
- **A5.11, "p and the 10-row baseline":** the last sentence, on a late level that differs from B, has no number; the arm behind it is (d).
- **"Limits":** "The effect of κ ≥ 10⁻³ where it binds rests on 2 to 5 ladders per condition in the study" (the κ floor arm, all E2); "The ridge refits of A5.5 number 0 to 62 per truth" (grid, E2 included).

### 3.2 Public conditions, already named in Amendment 5

- S2 truths Sa (0.5, 0.5, 86, 74), Sb (2, 0.25, 83, 77), Sc (10, 0.1, 70, 90), Sd (50, 0.03, 49, 109) and E1-S2 (2, 0.25, 100, 150) (T_e, t₀, F, A).
- The 19 truths of the merged test environment in (L): κ ∈ {0.05, 0.2, 0.5, 1, 2, 5} × c_μ ∈ {0, 0.5, 0.9}, β = 0, and (2, 0.5, 0.5).
- The two chain truths (0.5, 0.9, 0) and (0.5, 0.9, 1) at the five equal levels; the β arm at (0.5, 0.9, 0.3) and (0.5, 0.9, 0.5), at 0.5 % and 5 % (A5.11).
- T7: exponential truths τ = 5, 10, 20, 50, 100, 200 s; two exponentials of 10 s and 100 s; power-law truths with t_s = 0.5 s or 5 s (A5.6, (T7)); the baseline arm (B exact, or the mean of all rows before the jump) on `pl` (t_s 5 s) and `pl1` (t_s 0.5 s) at p = 1.3, 1.7, 2.0, at 0 and 5 %. The 3,000 fits of (T7) "with t_s = 0.5 s or 5 s" are, in the check run's T7 table, the 50 `pl` configurations at t_s 0.5 s or 5 s and the 25 `pl1` configurations at t_s 0.5 s, all with zero offset. The code also has power-law truths at t_s = 5 s with p = 0.6, 1, 1.3, 1.7, 2.

## 4. Discrepancies and gaps

- **Report and code.** None found.
- **Predictions and queue.** The offset arm of T7 ran with d = ±0.05 and ±0.02 as well as the ±0.1 and ±0.3 that the predictions file lists (Section 3.1 (d)).
- **Could not be confirmed.** Which T7 truths condition (c) covers. Which E2 series the polish was developed on. Which series the "306 chain ends" of A4.6 come from: the first version's study functions in the study code generate series from the merged test environment only, and no source ties the 306 to the grid that includes E2. Whether "8 to 19 of 30" in A5.11 includes the E2 truths and the crossed arms: the report of the identifiability study gives "9 to 17 of 30 at every level" for the same statement.
