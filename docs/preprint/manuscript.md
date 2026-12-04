# A pre-registered effective model of ultraweak photon emission from yeast cultures, tested on open data with held-out runs

[Authors: to be decided by the repository owner]

[Affiliations: to be decided]

Draft of 2026-12-04. Not peer reviewed. Not posted.

## Abstract

An open dataset [Vahalova2021; Vahalova2020data] records ultraweak light from yeast through three bioreactor growth runs and perturbation experiments. Before fitting, we registered an effective model of the count rate, whose per-cell emission can follow cell number or growth rate with an oxygen exponent as a further rung, and thirteen tests (sixteen verdicts) with thresholds. Shape parameters were fitted on one run and scored on two others. Amendments 4 to 6, made before the second real-data run, were written after the first run's output existed, and we say which results they can move. In the second run, which governs, ten verdicts were pass, three fail (one expected), two inconclusive and one not computable. Growth coupling earned its place on the held-out runs (growth-coupled share 0.977); the oxygen rung did not; and the fitted oxygen exponent, −0.4576, fell outside the registered range [0, 2]. A post hoc synthetic check describes how often such an exponent arises under one generator, and a post hoc measurement of the real probe finds that no arm of that check describes it; neither says anything about the real exponent. The model is a hypothesis, not evidence.

## 1. Introduction

The accepted sources of ultraweak light from cells are triplet excited carbonyls and singlet oxygen formed by the recombination of peroxyl radicals and the decomposition of dioxetanes (review-level consensus; [Pospisil2019; Fedorova2006; Romodin2021]).

Vahalová, Červinková and Cifra recorded the emission of *Saccharomyces cerevisiae* in a bioreactor with pH, oxygen and temperature probes, and published the raw files under CC BY 4.0 [Vahalova2021; Vahalova2020data]. They report that the emission rises with cell number, drops sharply at about 12 h while oxygen is still present, falls steeply after 1 mM ascorbate and transiently after 0.1 mM, and rises when Fenton reagent is added. They propose, without testing it, that emission is proportional to metabolically active biomass times a per-biomass rate of reactive-oxygen generation, with activity indicated by the growth rate [Vahalova2021].

We asked which ingredients of a small effective law, with the fast chemistry eliminated, transfer to held-out runs under a rule fixed in advance. Because the answer is easily shaped by the person fitting, we wrote the law, the ladder, the scoring rule and the tests with their thresholds into a specification before any model was fitted to the dataset, listed what had already been seen, and kept every later change as a dated amendment. That specification, docs/model-spec.md in the repository, is the registration: the first run's build (a9d34e3) carries it through Amendment 3, the second's (dc04f51) through Amendment 6, as their provenance lines state. It is the source of every statement of method below; the run records (results/) are the source of every result number.

The simulator is a hypothesis, not evidence. A pass does not establish the model, and a fail does not establish an alternative.

## 2. Methods

### 2.1 Data

The analysis uses version 10.5281/zenodo.4382343 of the dataset, tied to a SHA-256 checksum per file; the driver read 22 files and reported each checksum as matching (second-run record, Part A). They comprise bioreactor runs a, b and c, two ascorbate runs (0.1 and 1 mM), a medium file (S2), a flask file with glucose re-supply (S3) and twelve Fenton files at 0 to 10⁹ cells mL⁻¹ (spec, Section 1.1). The detector is a photon-counting module covering 300–650 nm (spec, Section 1.2; ledger C50). Cell density was not measured during any photon run; the only bioreactor growth data are from a separate, unpaired run (spec, Section 1.1; ledger C67). The probe columns are not labelled by the authors, and oxygen is in arbitrary units whose scale differs between runs (spec, Section 1.1; ledger C67). Outside the registered driver, on 2026-12-04, a post hoc program (Section 4.2) opened the probe files of runs a, b and c once through the repository's reader; only the time and pO₂ columns entered any output, and only checksums, row counts and three statistics per run with their placements were looked at. No pO₂ or bin value was printed, no photon file was opened, and that program ran neither `run` nor `check`.

### 2.2 The effective law

The expected count rate of run r is (spec, Section 2.3, Eqs. 1–4)

    C_r(t) = F + A_r·ℓ(t) + σ_r(t)
    σ_r(t) = G_r · u_r(t) · [ (1 − c_μ) + c_μ·φ_r(t) ] · o_r(t)^β
    du_r/dt = μ₀ · u_r · φ_r,   φ_r = (1 + κ)(1 − u_r) / (1 + κ − u_r),   u_r(t_½,r) = 1/2

F is a floor (dark rate plus steady medium emission). A_r·ℓ(t) is the decaying transient of the medium after light exposure, with shape parameters T_e and t₀ (spec, Eq. 6). u_r is a latent relative density growing at rate μ₀ and stopping with sharpness κ; φ_r is its relative growth rate. c_μ is the growth-coupled share of per-cell emission: at 0 emission follows cell number, at 1 the growth rate. o_r is the oxygen reading relative to its mean over 1–2 h, with exponent β. G_r, A_r and t_½,r are per-run nuisances.

The fast chemistry is eliminated by a quasi-steady-state reduction whose validity is assumed, not derived [Feliu2019]. An illustrative scheme gives a mechanistic range 0 ≤ β ≤ 2; that range, c_μ and β are labelled speculative (spec, Sections 2.1 and 2.3). The first omitted term of each small parameter gives a band U, following [Furnstahl2015], reported for the best accepted rung of the primary ladder on its fits to runs a, b and c (A3.9); the natural size of an omitted coefficient is assumed, and U decides no test (spec, Section 2.4).

### 2.3 Ladder, calibration, held-out scoring and detector rules

The rungs are nested (spec, Section 4.1): L0, density only (μ₀, κ); L1 adds c_μ; L2 adds β on top of L1. Growth coupling is tested first because, with no oxygen effect in the truth, an oxygen term on top of L0 was accepted in 16 of 16 synthetic replicates, on top of L1 in 0 of 16.

F, T_e and t₀ are fitted on S2 and then fixed. Shape parameters are fitted on run a, which the specification chose as least collinear with growth among runs with a normal probe scale (its figures: Section 4.2 here); on runs b and c only the nuisances are fitted (spec, Section 4.2). Data are averaged in 1 h bins from 1 h, the model is averaged over the same surviving seconds, and a bin's variance is C_i/Δ_i + (s·C_i)² with Δ_i its live seconds and s = 0.05 fixed in advance (spec, Sections 4.3 and 5.5).

The rule (spec, Section 4.3): "A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs." It "cannot give a significance level". Ladders calibrated on runs b and c are secondary, "reported but not decisive". Counts are Poisson (spec, Section 5.1). Fixed in advance (Section 5.4): zero-count blocks of 10 s or more and the 60 s after each, single seconds more than 8 Poisson SD above the local 300 s median, and the first 0.5 h of every bioreactor file are removed, and a window needs 80 % of its seconds; the Fenton files are exempt.

### 2.4 The registered tests

Section 6.2 of the specification states thirteen tests (Table 1; T9 in four parts), each with pass and fail conditions and "inconclusive" between them, and a blindness tag: blind, figure-level (the published figure suggests the outcome) or seen (numbers bearing on it were listed in advance). The specification expected T5 to fail and T12 likely to (Section 10).

### 2.5 Amendment history

Amendments 1 to 3 (2026-12-02) precede any real-data result. In the first real-data run an upper rung had a higher calibration χ² than a rung it contains, which nesting forbids, so the search had stopped short (Amendment 4, "What was seen"). Amendment 4 "was written AFTER the first real-data results had been seen": it adds nested starts, a polish and a convergence standard to the ladder fits and withdraws the first run's T9 (iii) and (iv). Amendment 5 "was also written after the first real-data results had been seen": it polishes the S2 calibration, bounds T_e and κ away from 0 and reports every F-dependent statistic also at F̂ ± 2 SD (the "band of F"); its constants were fixed from synthetic series by someone who had read the first run's output. Amendment 6 "was written after the first real-data run and before the second": it records the code's readings; one entry (A6.6), an owner's decision, changes an order of execution and "can move no statistic, verdict or table".

None changes a threshold, window, statistic definition or file assignment of Section 6. By A4.10 and A5.12 they can move every ladder output (rung table, T9 (i)–(iv), band of Section 2.4), the S2 calibration, T3, T5, T10, T11, T13, and T7 where t̂_s exceeds 10⁴ s; A4.7, A5.3, A5.6 and A5.7 add not-computable cases. The cost: T9 (iii) and (iv) were tagged blind, and "That no longer holds for any rerun … A reader may weigh the T9 (iii) and (iv) of the second run accordingly" (Amendment 4); Amendment 5 says the same of its rules. Synthetic conditions chosen after the first run's output was read are given in results/synthetic-study-conditions.md (A7.3).

The second run was made on 2026-12-03 under Amendment 6. Amendment 7, written after it, "changes no rule, reading, threshold, statistic or output" (A7.6). The driver draws no random numbers; a reviewer's rerun with the same binary gave byte-identical output (second-run record, file list, step 4).

## 3. Results

Numbers in this section are copied from results/2026-12-03-second-run/run.stdout unless another record is named. They are rounded for display to three significant figures, except χ² values, fitted shape parameters and the band-table values, given to the four decimals the record prints, and t_d, given to two decimals as in record Part D; the full values are in the record.

### 3.1 Standing of the two runs

The second run governs. Under A4.10 and A5.12 (results/README.md), the first run's T9 (iii) and (iv) are withdrawn and its other ladder output superseded. T1, T2, T4, T6, T7, T8, T12 and the checksums were expected identical and were, character for character; the statistics of S2, T3, T5, T10, T11, T13 and T9 (i)–(iii), no longer expected identical (A5.12: "A difference is reported with both values and is not a fault"), differ with the verdict unchanged (comparison-with-first-run.md). Verdicts differ only for T9 (iv) (pass with β̂ = 0.316, withdrawn; then fail) and L2 calibrated on run c ("no", then "yes").

### 3.2 Calibration on the medium file

S2 gives F = 76.9 cps, T_e = 9.64 h and t₀ = 0 (on its bound), with χ² = 0.2077 on 16 bins of 1 h and a fractional RMS of the residuals of 0.0057, so s stays at 0.05. R = 0.0057 lies in row 0.01 of the band of F (SD 21 cps): F− = 34.9 cps, F+ = 119 cps. The SD is a look-up from synthetic series ("This table is fixed", A5.8), not a measured uncertainty of F on these data: "It describes the scatter of F̂ under this generator, not under a misfit" (Amendment 5, Limits).

### 3.3 Registered outcomes

| Test | What it asks | Statistic (second run) | Verdict | Tag (Section 6.2) |
|---|---|---|---|---|
| T1 | Medium transient is not a single exponential | χ²/dof (i) = 1.34; (ii) = 0.0994 | fail | seen |
| T2 | Same transient shape at eightfold amplitude | R_c/R_S2 = 1.18 | pass | blind |
| T3 | Density and first-order oxygen cannot produce the drop | D_b = 0.872, Ω_b = 0.105; D_c = 0.845, Ω_c = 0.0662 | inconclusive | figure-level |
| T4 | Growth arrest (pH) marks the drop | \|t_pH − t_d\| = 0.208 h (b), 0.125 h (c) | pass | figure-level / blind per run |
| T5 | Cell-number scaling of spontaneous emission | Λ = 0.120, 0.155, 0.524 (a, b, c) | fail (expected) | figure-level |
| T6 | Cell-number scaling of Fenton emission | q = 0.595 | inconclusive | blind as to q |
| T7 | Power-law decay after Fenton reagent | median p = 0.821 | pass | seen for the first 30 s of file a; blind otherwise |
| T8 | Amplitude scaling of the late Fenton level | – | not computable | blind |
| T9 (i) | L1 earns its place | fall of χ²_b + χ²_c = 2556.3094 | pass | figure-level |
| T9 (ii) | ĉ_μ > 0.8 | ĉ_μ = 0.977 | pass | figure-level |
| T9 (iii) | L2 does not earn its place | fall of χ²_b + χ²_c = −5.2148 | pass | blind when registered; see 2.5 |
| T9 (iv) | β̂ in [0, 2] | β̂ = −0.4576 | fail | blind when registered; see 2.5 |
| T10 | No large store after 1 mM ascorbate | ρ = 0.0387 | pass | figure-level |
| T11 | No overshoot after 0.1 mM ascorbate | E/D = 0.0166 | pass | figure-level |
| T12 | Glucose re-supply restores emission | ratio 1.89 (t_g = 16 h), 2.30 (t_g = 17 h) | pass | fail or inconclusive called likely |
| T13 | One floor for all bioreactor files | last-hour means 94.4–131 cps against F = 76.9 cps | pass (flagged at F+) | seen |

Table 1. Registered outcomes of the second run. Pass and fail thresholds are those of Section 6.2 of the specification, printed beside each row in the record.

Of the sixteen verdicts, ten are pass, three fail, two inconclusive and one not computable. The specification's readings:

- **T1** fails by clause (i). A5.11: "A fail of T1 by clause (i) at a scatter of 1 % or below carries no information about the kernel" (the output gives a fractional RMS, 0.0057, not a scatter level).
- **T3** is inconclusive: Ω_b = 0.105 is not below 0.1; Ω assumes the probe zero is right.
- **T4** rests on the "unsupported assumption" (A1.3) that the probe and photon clocks share a zero: "An offset would enter test T4 one for one"; **T10** holds "if 1 mM ascorbate removes the source and not the store" and "gives a bound, not an estimate" (Sections 6.2, 7).
- **T5** fails as expected and cannot tell falling per-cell emission from growth slowing before arrest or a final cell number far below that of the unpaired growth run (note T5).
- **T7**: p ≤ 1.3 in ten of twelve files (p_d = 1.75, p_e = 1.40 exceed it); "A power law here does not establish a barrier distribution" (Section 3.4). Files g, h, k, l report unmarked t_s from 6.4204×10⁻⁷ to 7.9458×10⁻⁶ s.
- **T8** is not computable: in file d, ȳ(200–400 s) − B = −212 is not positive (A1.21).
- **T12** passes, against the stated expectation; its time axis may be spliced (Section 6.2).
- **T13** fails at F+, the only flag of the band of F; "Nothing formed at F− or F+ is a verdict" (A5.8).

### 3.4 Rung decisions

In the primary ladder (Fig. 2), L1 lowers the held-out χ² sum from 2687.4680 to 131.1586, and lowers it in each run (b: 1696.4917 to 27.5163; c: 990.9764 to 103.6423), so it earns its place. L2 raises the sum to 136.3735 (b: 41.2619; c: 95.1116) and does not. In both secondary ladders, which are not decisive, L1 and L2 both earn their place; calibrated on run c, c_μ sits on its bound of 1. At F− and F+ the primary decisions are the same.

Runs b and c bring 18 and 16 bins to scoring, and several residuals exceed U (Fig. 1): run c, 1.5 h bin, 117.0600 cps against U = 1.2642 cps; run c, 16.5 h, −63.3662 against 39.4582; run a, 11.5 h, −128.3461 against 88.9209.

### 3.5 The oxygen exponent

T9 (iv) reads β̂ from the L2 calibration fit on run a: β̂ = −0.4576, outside [0, 2], so the test fails. At F− and F+ the fit gives −0.1389 and −0.8863; the secondary L2 fits give −0.4308 (run b) and −0.0973 (run c) (Fig. 3). The specification's readings: β is constrained "only if about 1 or more" (Section 7); "A true β of 0 lies on an end of [0, 2], so β̂ falls on either side about equally … A pass or fail of (iv) at a β̂ near 0 says little" (A5.11; it does not say how near). T9 (iii) "has low power: it can fail only if β is about 1 or more (Section 4.3), so a pass says little" (Section 6.2); its pass means "β is below about 1", not "oxygen has no effect" (Section 4.3). The specification does not claim that oxygen modulates emission in these runs (Section 10).

## 4. Post hoc: chosen after the second run's output was seen

**Both steps below were designed after the second run's output had been read. They change no registered verdict, are not tests, and say nothing about the real oxygen exponent. Their code and outputs are not yet public**; the numbers are copied from their local reports.

### 4.1 Synthetic check of the exponent (2026-12-03 to 04)

The question: how often does the registered pipeline, under the repository's generator, give an exponent as far from zero as the recorded one (OBS, −0.4576264673839577) when the true exponent is zero? The check called the driver's code at build dc04f51. Synthetic runs had a systematic of SD 0.05 per 1 h bin and an hourly probe fluctuation w (S2: SD 0.0057, a study choice). Truths were the fitted primary L1 row with β = 0 and the fitted L2 row with β = OBS, at w SD 0.1 (arms 1 and 2, 300 replicates each, three ladders), and at w SD 0.03 and 0 (arms 6 to 9, 100 each, primary ladder only); three further arms (3 to 5) are not used here. That β was set to the full recorded value by "Change 1", appended to the plan at 22:12:58, after the run started at 22:11:52. Of 35 predictions written before any replicate, 34 fell in their planned range; the one outside (P33, arm 1) was β̂ negative at F̂, F− and F+ together, in 25 of 100 against a planned 30–55 %. At w SD 0.1 and β = 0, β̂ from run a had median 0.0128 and SD 0.2635. The whole observed pattern of rung decisions and β̂ signs occurred in 0 of 300 replicates under β = 0 (≤ 1.0 %, one-sided 95 %) and 22 of 300 under β = OBS; "That is a statement about these two generators, not about which truth holds. A ratio of frequencies is not a probability."

### 4.2 Measurement of the real probe's independent variation (2026-12-04)

The scatter of β̂ in the check is set mostly by w. To place the real probe, a program outside the registered driver opened the three probe files once (Section 2.1) and computed three statistics defined in advance. Ŵ_r is the hour-scale fluctuation: the median absolute second difference of the hourly means of ln pO₂, divided by a fixed constant, which under the generator estimates w. σ_lin,r is the linearised SD that β̂ of the L2 fit would have on run r at β = 0, with the generator's noise and this probe as the oxygen series; it is not an error bar for −0.4576. K_r is the check's collinearity statistic.

| Run | Ŵ | σ_lin | K | Placement by Ŵ | Placement by σ_lin |
|---|---|---|---|---|---|
| a | 0.0204 | 0.194 | −0.471 | between w = 0 and 0.03, close to neither | [0.0917, 0.199], contains w = 0.1 |
| b | 0.0346 | 0.264 | −0.361 | w = 0.03 (arms 6, 8) | [0.0551, 0.154] |
| c | 0.0289 | 0.355 | −0.606 | w = 0.03 (arms 6, 8) | [0.0578, 0.164] |

Table 2. Measured probe statistics, rounded to three significant figures, and their placement among the synthetic levels w (probe report, Sections 3 and 4). The intervals describe the estimator's scatter under the generator, not a confidence interval for the real probe.

The two placements disagree in all three runs. In the report's terms, the generator's probe "does not describe the real probe"; the scatter of β̂ attached to the arms placed by Ŵ does not carry over; and the arm placed by σ_lin matches the real probe "only in the linearised scatter of β̂_a". No single arm describes the real probe, so how far from zero is far stays open. Both bracketing sets, with no preference between the truths:

| Arm (w, β) | β̂_a ≤ OBS | \|β̂_a\| ≥ \|OBS\| | L2 earns, primary |
|---|---|---|---|
| 7 (0, 0) | 34/100 | 79/100 | 2/100 |
| 9 (0, OBS) | 50/100 | 82/100 | 6/100 |
| 6 (0.03, 0) | 28/100 | 52/100 | 1/100 |
| 8 (0.03, OBS) | 55/100 | 69/100 | 20/100 |
| 1 (0.1, 0) | 17/300 | 34/300 | 2/300 |
| 2 (0.1, OBS) | 141/300 | 142/300 | 108/300 |

Table 3. Frequencies from the synthetic check for the arms that bracket run a by Ŵ (6 to 9) and the arm placed by σ_lin (w = 0.1; arms 1, 2). The probe report: "neither table is the generator's statement for a probe like the real one"; the frequencies of arms 1 to 3 other than the scatter of β̂ (rungs earned, the whole pattern of Section 4.1, the band of F) "were made with a probe of a different kind and are not known for a probe like the real one".

The measured K lies below the synthetic 10 % point at every level in every run; the specification's collinearity of 0.5, 0.9 and 0, for which it records no definition, is not reproduced under the check's.

### 4.3 Limits, as the two reports state them

- The generator has the model exactly true. "The real held-out χ² values are several times what noise at s = 0.05 gives, so the real misfit is structured", and "the frequencies of 'earns its place' do not carry over to the real runs, in either direction" (check report).
- The secondary ladders and the band of F were run only at w SD 0.1. The generator does not reproduce how the real β̂ moved with F: the check report gives −0.7474 for β̂(F+) − β̂(F−), reached by no replicate.
- Ŵ is calibrated on the generator's time structure: white noise on the 1 h grid reads about 1.34 times too high, a neighbour correlation of 0.8 about half. σ_lin is first-order, under a simulator whose model is exactly true. The bins assume shared probe and photon clock zeros (A1.3).
- The truths are fitted values of the same run: "This is a post hoc self-consistency check, not a test."

## 5. Discussion

This section goes beyond the specification's readings, within the records.

**What agrees with the original authors' findings** [Vahalova2021]: a sharp drop in each run (t_d = 12.92, 13.25 and 13.33 h of file time, about 1 h later than the published axis; spec, "How to read"); a steep fall after 1 mM ascorbate, net emission 0.5–1 h later being 0.0387 of its level before (T10); and Fenton net counts rising from 0 to 10⁷ to 10⁸ cells mL⁻¹ (T6). These are re-measurements on the authors' files, not independent confirmations. T11 is this work's test, not their finding.

**What this work adds.** Registered tests of one effective law, all outcomes reported. Letting per-cell emission follow the latent growth rate lowers the held-out χ² sum from 2687.4680 to 131.1586. L0 can only "rise and plateau" (spec, Section 4.1), so this fall first of all records a drop that a monotonic density curve cannot make. ĉ_μ is 0.977 at F̂, 0.954 at F− and 1 (on bound) at F+, and c_μ "trades against any error in F" (spec, Section 7). This is consistent with the authors' untested proposal that emission follows growth-rate-indicated activity, without establishing it (Limitations). The oxygen term does not transfer in the primary ladder, and its exponent has the sign the illustrative scheme excludes. β is constrained only if about 1 or more (spec, Section 7); Section 4 cannot say which truth holds, nor which arm of the check applies to the real probe. The sign of β̂ is an open point, not a finding.

The dataset cannot test proton-motive force or ATP demand (spec, Section 8).

## 6. Limitations

- **One dataset, one laboratory, three bioreactor runs** [Vahalova2020data], one ascorbate run per dose; held-out scoring uses two runs, and the rule gives no significance level.
- **No measured cell density** alongside the photons (ledger C67); the growth curve is latent.
- **The oxygen probe is not an independent input.** Its zero is assumed, its gain differs between runs, and oxygen is consumed by the cells (spec, Section 7); the dataset has no oxygen manipulation, and the synthetic check's probe does not describe the real one (Section 4.2).
- **No dark file; a wide band of F.** Dark rate and medium emission cannot be separated (spec, Section 5.2). The band runs from 34.9 to 119 cps, and β̂ moves from −0.1389 to −0.8863 across it.
- **Tests that were not blind.** T1, T7 and T13 were tagged seen, and T3, T4, T5, T10, T11 and T9 (i), (ii) wholly or partly figure-level. Amendments 4 to 6 came after the first run's output existed, 4 and 5 written or reviewed by authors or reviewers who had read it; any statistic they changed may be weighed accordingly (Section 2.5).
- **Misfit on held-out runs.** The best accepted model leaves residuals outside its own band U (Section 3.4, Fig. 1); the rule compares rungs and does not show any rung adequate. The synthetic studies behind the amendments had the model exactly true (spec, Section 11); their code is not published.
- **Growth coupling is not specific to reactive-oxygen chemistry.** c_μ measures how far emission follows the latent growth rate rather than density; nothing ties it to a radical pathway (spec, Section 10), and a change of emitter mix or spectral overlap at the metabolic switch also enters 1 − c_μ (Section 5.3).
- **Searches.** Convergence marks are not a proof of a global minimum (Amendment 4).

## 7. What data would decide the open points

- A dark recording of the same detector and vessel.
- Cell density measured in the photon runs.
- Graded oxygen at fixed growth state with a calibrated probe zero, so that oxygen varies independently of growth by design, to measure β; no source read reports emission against graded oxygen partial pressure in cells [Prasad2011; Oros2018; Vahalova2021; Bereta2021] (ledger C09).
- More runs, from more than one laboratory.
- Several ascorbate doses with replicates (spec, Section 6.2, dose scaling).
- Glucose re-supply with a marked addition time, and spectrally resolved detection.

## 8. Data and code availability

The dataset is [Vahalova2020data], doi:10.5281/zenodo.4382342 (files of version 10.5281/zenodo.4382343), CC BY 4.0. The specification, driver, ledger and run records (results/, commit d2d5cff) are in the repository [URL to be added by the owner]. Figures 1–3 are drawn by docs/preprint/make_figures.py from the second run's record. The code and outputs of both post hoc steps of Section 4 are not yet public.

## 9. Use of AI agents

[Statement to be worded by the owner.]

## Figures

![Figure 1](figures/fig1_band.png)

**Figure 1.** Best accepted rung of the primary ladder (L1, shape fitted on run a) against the 1 h-bin means of runs a, b and c. Points: ȳ; line: C̄, the model's bin means; shaded: C̄ ± U, the band of the neglected order (Section 2.4 of the specification), not a statistical error band; it decides no test. Source: the table "Band of Section 2.4", lines 48–103 of results/2026-12-03-second-run/run.stdout.

![Figure 2](figures/fig2_rungs.png)

**Figure 2.** Sum of the held-out χ² over the two held-out runs of each ladder (b and c for the primary; a and c, a and b for the secondary), per rung, log scale. "earns" marks a rung that earned its place under the rule of Section 4.3. Only the ladder calibrated on run a is decisive. Source: column "Sum held out" and "Earns its place" of the rung-score table, lines 32–40 of run.stdout.

![Figure 3](figures/fig3_beta.png)

**Figure 3.** Fitted oxygen exponent β of rung L2 against the registered range of T9 (iv). Primary ladder at F̂ (the verdict, line 22 of run.stdout), F− (line 118) and F+ (line 138); L2 rows of the ladders calibrated on runs b (line 37) and c (line 40), which are not decisive. Labels are rounded to four decimals. The five values come from the same data (one run's fit at three values of F, and two secondary calibrations) and are not independent; the record prints no uncertainty for any β̂. Nothing at F− or F+ is a verdict.

## References

Keys resolve in docs/preprint/references.bib.

- [Bereta2021], [Fedorova2006], [Feliu2019], [Furnstahl2015], [Oros2018], [Pospisil2019], [Prasad2011], [Romodin2021], [Vahalova2020data], [Vahalova2021].
