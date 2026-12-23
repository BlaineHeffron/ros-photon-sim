# A pre-specified effective model of ultraweak photon emission from yeast cultures, tested on open data with held-out runs

Blaine Heffron

Independent researcher

Preprint, 2026-12-22. Not peer reviewed.

## Abstract

An open dataset [Vahalova2021; Vahalova2020data] records ultraweak light from yeast through three bioreactor growth runs and perturbation experiments. Before fitting the data, we pre-specified an effective model of the count rate, whose cell emission can follow cell number or its growth rate dN/dt, with an oxygen exponent as a further rung, and thirteen tests (sixteen verdicts) with thresholds. Shape parameters were fitted on one run and scored on two others. Amendments 4 to 6, made before the second real-data run, were written after the first run's output existed, and we say which results they can move. In the second run, which governs, ten verdicts were pass, three fail (one expected), two inconclusive and one not computable. Growth coupling earned its place on the held-out runs (fitted growth-coupled share 0.977); the oxygen rung did not; and the fitted oxygen exponent, −0.4576, fell outside the pre-specified range [0, 2]. A post hoc synthetic check and a post hoc measurement of the real probe say nothing about the real exponent. The model is a hypothesis, not evidence.

## 1. Introduction

The accepted sources of ultraweak light from cells are triplet excited carbonyls and singlet oxygen formed by the recombination of peroxyl radicals and the decomposition of dioxetanes (review-level consensus; [Pospisil2019; Fedorova2006; Romodin2021]).

Vahalová, Červinková and Cifra recorded the emission of *Saccharomyces cerevisiae* in a bioreactor with probes, and published the raw files under CC BY 4.0 [Vahalova2021; Vahalova2020data]. They report that the emission rises with cell number, drops sharply at about 12 h while oxygen is still present, falls steeply after 1 mM ascorbate and transiently after 0.1 mM, and, in separate dish samples, rises when Fenton reagent is added. They propose, without testing it, that emission is proportional to metabolically active biomass times a per-biomass rate of reactive-oxygen generation, with activity indicated by the growth rate [Vahalova2021].

We asked which ingredients of an effective law, with the fast chemistry eliminated, transfer to held-out runs under a rule fixed in advance. As this work's own choice, the law, the scoring rule and the tests with their thresholds were pre-specified: written in a public specification in the repository, docs/model-spec.md, before any fit to the dataset, with what had already been seen listed and every later change kept as a dated amendment. GitHub records the merge of the specification at 2026-12-02T11:08:40Z (pull request #2) and of Amendments 1 to 3 at 14:18:12Z, 15:52:03Z and 23:37:22Z (#5, #6, #9). The first run's record gives its build (a9d34e3, through Amendment 3) at 2026-12-02T20:34:19−05:00, later than all four; the second run's build (dc04f51) carries Amendment 6. The author states that the repository was public then. There was no external registry; "registered" in the specification and records means pre-specified in this sense. The specification is the source of every statement of method below; the run records (results/) are the source of every result number.

The simulator is a hypothesis, not evidence. A pass does not establish the model, and a fail does not establish an alternative.

## 2. Methods

### 2.1 Data

The analysis uses version 10.5281/zenodo.4382343 of the dataset; the driver read 22 files, each matching its recorded SHA-256 (second-run record, Part A): bioreactor runs a, b and c (a photon and a probe file each), two ascorbate runs (0.1 and 1 mM), a medium file (S2), a flask file with glucose re-supply (S3) and twelve Fenton files (spec, Section 1.1). The detector spans 300–650 nm (ledger C50). Cell density was not recorded for the photon runs of the published Fig. 4, the probe columns are unlabelled, and oxygen is in arbitrary units whose scale differs between runs (spec, Section 1.1; ledger C67). Outside the test driver, on 2026-12-04, a post hoc program (Section 4.2) opened the probe files of runs a, b and c once through the repository's reader; only the time and pO₂ columns entered any output, and only checksums, row counts and three statistics per run with their placements were looked at. No pO₂ or bin value was printed, no photon file was opened, and that program ran neither `run` nor `check`.

### 2.2 The effective law

The expected count rate of run r is (spec, Section 2.3, Eqs. 1–4)

    C_r(t) = F + A_r·ℓ(t) + σ_r(t)
    σ_r(t) = G_r · u_r(t) · [ (1 − c_μ) + c_μ·φ_r(t) ] · o_r(t)^β
    du_r/dt = μ₀ · u_r · φ_r,   φ_r = (1 + κ)(1 − u_r) / (1 + κ − u_r),   u_r(t_½,r) = 1/2

F is a floor (dark rate plus medium emission); A_r·ℓ(t) is the medium's decaying transient, given the form of a decay after light exposure and shaped by T_e and t₀; the form is speculative and the origin open (spec, Section 3.2). u_r is a latent relative density (speculative) growing at an early specific rate μ₀ and stopping with sharpness κ (speculative); φ_r is its relative specific growth rate. c_μ is the growth-coupled share of per-cell emission: at fixed oxygen, at 0 emission follows cell number, at 1 the growth rate dN/dt. o_r is the relative oxygen reading, on the unsupported assumption that the probe zero is right, with exponent β; G_r, A_r and t_½,r are per-run nuisances.

The fast chemistry is eliminated by a quasi-steady-state reduction assumed, not derived, to be valid [Feliu2019]. An illustrative scheme gives a mechanistic range 0 ≤ β ≤ 2; that range, c_μ and β are labelled speculative (spec, Sections 2.1 and 2.3). The first omitted term of each small parameter gives a band U, following [Furnstahl2015], reported for the best accepted primary rung on runs a, b and c (A3.9); it assumes omitted coefficients of natural size and decides no test (spec, Section 2.4).

### 2.3 Ladder, calibration, held-out scoring and detector rules

The rungs are nested (spec, Section 4.1): L0, density only (μ₀, κ); L1 adds c_μ; L2 adds β on top of L1. Growth coupling is tested first because, with no oxygen effect in the truth, an oxygen term on top of L0 was accepted in 16 of 16 synthetic replicates, on top of L1 in 0 of 16.

F, T_e and t₀ are fitted on S2 and then fixed. Shape parameters are fitted on run a, which the specification chose as least collinear with growth among runs with a normal probe scale (its figures: Section 4.2 here); on runs b and c only the nuisances are fitted (spec, Section 4.2). Data are averaged in 1 h bins from 1 h, the model is averaged over the same surviving seconds, and a bin's variance is C_i/Δ_i + (s·C_i)² with Δ_i its live seconds and s = 0.05 fixed in advance, to be raised only if the fractional RMS of the S2 residuals exceeded it (spec, Sections 4.3 and 5.5).

The rule (spec, Section 4.3): "A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs." It "cannot give a significance level". Ladders calibrated on runs b and c are secondary, "reported but not decisive". Fixed in advance (spec, Section 5.4): zero-count blocks of 10 s or more and the 60 s after each, single seconds more than 8 Poisson SD above the local 300 s median, and the first 0.5 h of every bioreactor file are removed, and a window needs 80 % of its seconds; the Fenton files are exempt.

### 2.4 The pre-specified tests

Section 6.2 of the specification states thirteen tests (Table 1; T9 in four parts) with pass and fail conditions, "inconclusive" between them, and a tag: blind, figure-level (the published figure suggests the outcome) or seen (relevant numbers were listed in advance). The specification expected T5 to fail and T12 likely to (its Section 10).

### 2.5 Amendment history

Amendments 1 to 3 (2026-12-02) precede any real-data fit or test statistic. In the first real-data run an upper rung fitted worse than a rung it contains, so the search had stopped short (Amendment 4, "What was seen"). Amendment 4 "was written AFTER the first real-data results had been seen": it adds nested starts, a polish and a convergence standard to the ladder fits and withdraws the first run's T9 (iii) and (iv). Amendment 5 "was also written after the first real-data results had been seen": among other rules, it reports every statistic of the specification's Section 6 that depends on F also at F̂ ± 2 SD (the "band of F"); its constants were fixed from synthetic series by someone who had read the first run's output. Amendment 6 "was written after the first real-data run and before the second"; one entry (A6.6), an owner's decision, changes an order of execution and "can move no statistic, verdict or table".

None changes a threshold, window, statistic definition or file assignment of the specification's Section 6. By A4.10 and A5.12 they can move every ladder output (rung table, T9 (i)–(iv), band of spec Section 2.4), the S2 calibration, T3, T5, T10, T11, T13, and T7 where t̂_s exceeds 10⁴ s; A4.7, A5.3, A5.6 and A5.7 add not-computable cases. The cost: T9 (iii) and (iv) were tagged blind, and "That no longer holds for any rerun … A reader may weigh the T9 (iii) and (iv) of the second run accordingly" (Amendment 4); Amendment 5 says the same of its rules. Synthetic conditions chosen after the first run's output was read are given in results/synthetic-study-conditions.md (A7.3).

The second run was made on 2026-12-03 under Amendment 6. Amendment 7, written after it, "changes no rule, reading, threshold, statistic or output" (A7.6). A rerun with the same binary gave byte-identical output (second-run record, step 4).

## 3. Results

Numbers here are copied from results/2026-12-03-second-run/run.stdout unless another record is named, rounded to three significant figures except the χ² values of the ladders and their falls, β and band-table values (four decimals), χ² and RMS of S2 (as printed) and t_d (two decimals, as in record Part D).

### 3.1 Standing of the two runs

The second run governs. Under A4.10 and A5.12 (results/README.md), the first run's T9 (iii) and (iv) are withdrawn and its other ladder output superseded. T1, T2, T4, T6, T7, T8, T12 and the checksums are identical, as expected; the statistics of S2, T3, T5, T10, T11, T13 and T9 (i)–(iii), no longer expected identical (A5.12: "A difference is reported with both values and is not a fault"), differ with the verdict unchanged (comparison-with-first-run.md). The only verdict that differs is T9 (iv) (pass with β̂ = 0.3161, withdrawn; then fail); the only rung decision that differs is L2 calibrated on run c ("no", then "yes").

### 3.2 Calibration on the medium file

S2 gives F = 76.9 cps, T_e = 9.64 h and t₀ = 0 (on its bound), χ² = 0.2077 on 16 bins and a fractional RMS of 0.0057, so s stays at 0.05. R = 0.0057 lies in row 0.01 of the band of F (SD 21 cps): F− = 34.9 cps, F+ = 119 cps. The SD is a look-up from synthetic series ("This table is fixed", A5.8), not a measured uncertainty of F on these data: "It describes the scatter of F̂ under this generator, not under a misfit" (Amendment 5, Limits).

### 3.3 Outcomes of the pre-specified tests

| Test | What it asks | Statistic (second run) | Verdict | Tag (spec, Section 6.2) |
|---|---|---|---|---|
| T1 | Medium transient is not a single exponential | χ²/dof (i) = 1.34; (ii) = 0.0994 | fail | seen |
| T2 | Same transient shape at eightfold amplitude | R_c/R_S2 = 1.18 | pass | blind |
| T3 | Density and first-order oxygen cannot produce the drop | D_b = 0.872, Ω_b = 0.105; D_c = 0.845, Ω_c = 0.0662 | inconclusive | figure-level |
| T4 | pH slope increases fastest at the drop (spec T4 reads this as "Growth arrest marks the drop", with no source given) | \|t_pH − t_d\| = 0.208 h (b), 0.125 h (c) | pass | figure-level / blind per run |
| T5 | Cell-number scaling of spontaneous emission | Λ = 0.120, 0.155, 0.524 (a, b, c) | fail (expected) | figure-level |
| T6 | Cell-number scaling of Fenton emission | q = 0.595 | inconclusive | blind as to q |
| T7 | Power-law decay after Fenton reagent | p ≤ 1.3 in 10 of 12 files; exponential χ²/dof > 2 in 12 of 12; median p = 0.821 | pass | seen for the first 30 s of file a; blind otherwise |
| T8 | Amplitude scaling of the late Fenton level | – | not computable | blind |
| T9 (i) | L1 earns its place | fall of χ²_b + χ²_c = 2556.3094 | pass | figure-level |
| T9 (ii) | ĉ_μ > 0.8 | ĉ_μ = 0.977 | pass | figure-level |
| T9 (iii) | L2 does not earn its place | fall of χ²_b + χ²_c = −5.2148 | pass | blind when specified; see 2.5 |
| T9 (iv) | β̂ in [0, 2] | β̂ = −0.4576 | fail | blind when specified; see 2.5 |
| T10 | No large store after 1 mM ascorbate | ρ = 0.0387 | pass | figure-level |
| T11 | No overshoot after 0.1 mM ascorbate | E/D = 0.0166 | pass | figure-level |
| T12 | Glucose re-supply restores emission | ratio 1.89 (t_g = 16 h), 2.30 (t_g = 17 h) | pass | fail or inconclusive called likely |
| T13 | One floor for all bioreactor files | last-hour means 94.4–131 cps against F = 76.9 cps | pass (flagged at F+) | seen |

Table 1. Outcomes of the pre-specified tests in the second run; thresholds as in spec Section 6.2.

Of the sixteen verdicts, ten are pass, three fail, two inconclusive and one not computable. The specification's readings:

- **T1** fails by clause (i). A5.11: "A fail of T1 by clause (i) at a scatter of 1 % or below carries no information about the kernel" (the output gives a fractional RMS, 0.0057, not a scatter level).
- **T3** is inconclusive: Ω_b = 0.105 is not below 0.1; Ω assumes the probe zero is right.
- **T4** rests on the "unsupported assumption" (A1.3) that the probe and photon clocks share a zero: "An offset would enter test T4 one for one"; **T10** holds "[i]f 1 mM ascorbate removes the source and not the store" and "gives a bound, not an estimate" (spec, Sections 6.2, 7).
- **T5** fails as expected and cannot tell falling per-cell emission from growth slowing before arrest or a final cell number far below that of a separate, unpaired growth run (note T5).
- **T7**: p ≤ 1.3 in ten of twelve files (p_d = 1.75, p_e = 1.40 exceed it); "A power law here does not establish a barrier distribution" (spec, Section 3.4). Files g, h, k and l return t_s from 6.42×10⁻⁷ to 7.95×10⁻⁶ s, which no rule marks (A5.6 sets only an upper limit).
- **T8** is not computable: in file d, ȳ(200–400 s) − B = −212 is not positive (A1.21).
- **T12** passes, against the stated expectation; its time axis may be spliced (spec, Section 6.2).
- **T13** fails at F+, the only flag of the band of F; "Nothing formed at F− or F+ is a verdict" (A5.8).

### 3.4 Rung decisions

In the primary ladder (Fig. 2), L1 lowers the held-out χ² sum from 2687.4680 to 131.1586, and in each run (b: 1696.4917 to 27.5163; c: 990.9764 to 103.6423), so it earns its place. L2 raises the sum to 136.3735 (b: 41.2619; c: 95.1116) and does not. In both secondary ladders, which are not decisive, L1 and L2 both earn their place, and at F− and F+ the primary decisions are the same.

Runs b and c score 18 and 16 bins; several residuals exceed U (Fig. 1): run c, 1.5 h bin, 117.0600 cps against U = 1.2642 cps; run c, 16.5 h, −63.3662 against 39.4582; run a, 11.5 h, −128.3461 against 88.9209.

### 3.5 The oxygen exponent

T9 (iv) reads β̂ from the L2 calibration fit on run a: β̂ = −0.4576, outside [0, 2], so the test fails. At F− and F+ the fit gives −0.1389 and −0.8863; the secondary L2 fits give −0.4308 (run b) and −0.0973 (run c) (Fig. 3). The specification's readings: β is constrained "only if about 1 or more" (spec, Section 7); "A true β of 0 lies on an end of [0, 2], so β̂ falls on either side about equally … A pass or fail of (iv) at a β̂ near 0 says little" (A5.11; it does not say how near). T9 (iii) "has low power: it can fail only if β is about 1 or more (Section 4.3), so a pass says little" (spec, Section 6.2); its pass means "β is below about 1", not "oxygen has no effect" (spec, Section 4.3), a reading that rests on synthetic series and bounds no real exponent. The specification does not claim that oxygen modulates emission in these runs (spec, Section 10).

## 4. Post hoc: chosen after the second run's output was seen

**Both steps below were designed after the second run's output had been read. They change no pre-specified verdict, are not tests, and say nothing about the real oxygen exponent. Their reports, plans, code and outputs are in results/posthoc/2026-12-03-beta-check/ and results/posthoc/2026-12-04-probe-w/**, cleaned as results/posthoc/README.md states; the numbers are copied from their reports.

### 4.1 Synthetic check of the exponent (2026-12-03 to 04)

The question: under the repository's generator, how often does the pipeline give an exponent as far from zero as the recorded one (OBS, −0.4576264673839577) when the true exponent is zero? The check called the driver's code at build dc04f51, with a systematic of SD 0.05 per 1 h bin (0.0057 for S2, a study choice) and an hourly probe fluctuation w. Truths were the fitted primary L1 row with β = 0 and the L2 row with β = OBS: at w SD 0.1 (arms 1 and 2, 300 replicates each, three ladders) and at w SD 0.03 and 0 (arms 6 to 9, 100 each, primary ladder only); arms 3 to 5 are not used here. β = OBS took the full recorded value by "Change 1", appended to the plan at 22:12:58, after the run started at 22:11:52. Of 35 predictions written beforehand, 34 held; P33 (β̂ negative at F̂, F− and F+ together under β = 0) came in at 25 of 100 against a planned 30–55 %. At w SD 0.1 and β = 0, β̂ from run a had median 0.0128 and SD 0.2635 (299 replicates; in one S2 did not converge). The whole observed pattern of rung decisions and β̂ signs occurred in 0 of 300 replicates under β = 0 (≤ 1.0 %, one-sided 95 %) and 22 of 300 under β = OBS; "That is a statement about these two generators, not about which truth holds. A ratio of frequencies is not a probability."

### 4.2 Measurement of the real probe's variation (2026-12-04)

The check's β̂ scatter is set mostly by w. To place the real probe, a program outside the driver opened the three probe files once (Section 2.1) and computed three statistics defined in advance. Ŵ_r is the hour-scale fluctuation: a scaled median absolute second difference of hourly means of ln pO₂, which under the generator estimates w. σ_lin,r is the linearised SD that β̂ of the L2 fit would have on run r at β = 0, with the generator's noise and this probe as the oxygen series; it is not an error bar for −0.4576. K_r is the check's collinearity statistic: the correlation, over the 1 h bins, of u with u·z, where u is the growth curve of the β = 0 truth and z the standardised bin mean of o_r.

| Run | Ŵ | σ_lin | K | Placement by Ŵ | Placement by σ_lin |
|---|---|---|---|---|---|
| a | 0.0204 | 0.194 | −0.471 | between w = 0 and 0.03, close to neither | w in [0.0917, 0.199], contains w = 0.1 |
| b | 0.0346 | 0.264 | −0.361 | w = 0.03 (arms 6, 8) | w in [0.0551, 0.154] |
| c | 0.0289 | 0.355 | −0.606 | w = 0.03 (arms 6, 8) | w in [0.0578, 0.164] |

Table 2. Measured probe statistics, rounded to three significant figures, and their placement among the synthetic levels w (probe report, Sections 3 and 4). The intervals describe the estimator's scatter under the generator, not a confidence interval for the real probe.

The two placements disagree in all three runs. In the report's terms, the generator's probe "does not describe the real probe"; the scatter of β̂ attached to the arms placed by Ŵ does not carry over; and the arm placed by σ_lin matches the real probe "only in the linearised scatter of β̂_a". No single arm describes the real probe, so how far from zero is far stays open. All seven predictions of the probe plan, written before the files were opened, held, among them that the two placements for run a would disagree. The two sets of arms, with no preference between the truths:

| Arm (w, β) | β̂_a ≤ OBS | \|β̂_a\| ≥ \|OBS\| | L2 earns, primary |
|---|---|---|---|
| 7 (0, 0) | 34/100 | 79/100 | 2/100 |
| 9 (0, OBS) | 50/100 | 82/100 | 6/100 |
| 6 (0.03, 0) | 28/100 | 52/100 | 1/100 |
| 8 (0.03, OBS) | 55/100 | 69/100 | 20/100 |
| 1 (0.1, 0) | 17/300 | 34/300 | 2/300 |
| 2 (0.1, OBS) | 141/300 | 142/300 | 108/300 |

Table 3. Frequencies from the synthetic check for the arms that bracket run a by Ŵ (6 to 9) and the arm placed by σ_lin (w = 0.1; arms 1, 2). Denominators are all replicates; one each in arms 1, 6, 8 and 9 had no ladder (S2 not converged) and counts as not meeting a condition. The probe report: "neither table is the generator's statement for a probe like the real one"; the frequencies of arms 1 to 3 other than the scatter of β̂ (rungs earned, the whole pattern of Section 4.1, the band of F) "were made with a probe of a different kind and are not known for a probe like the real one".

The measured K lies below the synthetic 10 % point at every level in every run; the specification's collinearity of 0.5, 0.9 and 0, for which it records no definition, is not reproduced under the check's.

### 4.3 Limits, as the two reports state them

- The generator has the model exactly true. "The real held-out χ² values are several times what noise at s = 0.05 gives, so the real misfit is structured", and "the frequencies of 'earns its place' do not carry over to the real runs, in either direction" (check report).
- The secondary ladders and the band of F were run only at w SD 0.1 (arms 1 and 2; the band for the first 100 replicates of each). The generator does not reproduce how the real β̂ moved with F: the check report gives −0.7474 for β̂(F+) − β̂(F−), reached by no replicate.
- Ŵ is calibrated on the generator's time structure (white noise on the 1 h grid reads about 1.34 times too high, a neighbour correlation of 0.8 about half); σ_lin is first-order, under a model exactly true; the bins assume shared probe and photon clock zeros (A1.3).
- The truths are fitted values of the same run: "This is a post hoc self-consistency check, not a test."

## 5. Discussion

Beyond the specification's readings.

**What agrees with the original authors' findings** [Vahalova2021], re-measured on their own files, so not independent confirmations: a sharp drop in each run (t_d = 12.92, 13.25 and 13.33 h of file time, about 1 h later than the published axis; spec, "How to read"); a steep fall after 1 mM ascorbate, net emission 0.5–1 h later at 0.0387 of its level before (T10); and Fenton net counts rising from 0 to 10⁷ to 10⁸ cells mL⁻¹ (T6). T11 is this work's test, not their finding.

**What this work adds.** Letting per-cell emission follow the latent specific growth rate lowers the held-out χ² sum from 2687.4680 to 131.1586. L0 can only "rise and plateau" (spec, Section 4.1), so this fall first of all records a drop that a monotonic density curve cannot make. ĉ_μ is 0.977 at F̂, 0.954 at F− and 1 (on bound) at F+, and c_μ "trades against any error in F" (spec, Section 7). This is consistent with the authors' untested proposal, without establishing it (Limitations). The oxygen term does not transfer in the primary ladder, and its exponent has the sign the illustrative scheme excludes. The negative sign of β̂ is not a finding; the sign of the real exponent is open.

**A later exclusion study.** After this analysis, exclusion tests of the oxygen exponent were specified (docs/exclusion-tests-spec.md) and run once, on 2026-12-10 (results/2026-12-10-exclusion-run/). They are exploratory: the specification was written after both real-data runs, on files already seen (its Status and Section A), and changes no verdict here. The cuts were fixed by a synthetic study before the run (its Amendment 1), which also demoted six of the seven rules for their error rates; a demoted rule decides nothing. The seventh, D-1, fired, as was expected when it was written: "In all three runs the drop of net emission exceeds what a quench by oxygen allows for the rise of the reading at the drop, with the probe zero as the spec assumes it. Quenching can only modulate a signal whose drop has another cause." This establishes no other cause. On the exponent the record states: "The oxygen exponent of the registered model is not interpretable in these files: nothing computed here separates it from the regression of a structured misfit on a slow course of the reading."

The dataset cannot test proton-motive force or ATP demand (spec, Section 8).

## 6. Limitations

- **One dataset, one laboratory, three bioreactor runs** [Vahalova2020data], one ascorbate run per dose; the rule gives no significance level.
- **No measured cell density in the photon runs of Fig. 4** (ledger C67); growth is latent.
- **The oxygen probe is not an independent input.** Its zero is assumed, its gain differs between runs, and oxygen is consumed by the cells (spec, Section 7); the synthetic check's probe does not describe the real one (Section 4.2). On D-1 of Section 5, the exclusion specification (its Section 3.5) says: "Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." "The same holds for Ω⁺."
- **No dark file; a wide band of F.** Dark rate and medium emission cannot be separated (spec, Section 5.2). The band runs from 34.9 to 119 cps, and β̂ moves from −0.1389 to −0.8863 across it.
- **Tests that were not blind.** T1 and T13 were tagged seen, T7 in part, and T3, T4, T5, T10, T11 and T9 (i), (ii) wholly or partly figure-level. Amendments 4 to 6 came after the first run's output existed, 4 and 5 written or reviewed by agents who had read it; statistics they changed may be weighed accordingly (Section 2.5). The exclusion tests of Section 5 were written after the output of both runs had been seen.
- **Misfit on held-out runs.** The best accepted model leaves residuals outside its own band U (Fig. 1); the rule compares rungs and does not show any rung adequate. The synthetic studies behind Amendments 4 and 5 had the model exactly true (spec, Section 12); their code, outputs and reports are unpublished, their conditions and summary figures published (A7.3).
- **Growth coupling is not specific to reactive-oxygen chemistry.** c_μ measures how far emission follows growth of the latent density rather than the density itself; nothing ties it to a radical pathway (spec, Section 10), and a change of emitter mix or spectral overlap at the metabolic switch also enters 1 − c_μ (spec, Section 5.3).

## 7. What data would decide the open points

- A dark recording of the same detector and vessel.
- Cell density measured in the photon runs.
- Graded oxygen at fixed growth state with a calibrated probe zero; no source read reports emission against graded oxygen partial pressure in cells [Prasad2011; Oros2018; Vahalova2021; Bereta2021] (ledger C09).
- More runs and laboratories.
- Several ascorbate doses with replicates (spec, Section 6.2).
- Glucose re-supply with a marked addition time, and spectrally resolved detection.

## 8. Data and code availability

The dataset is [Vahalova2020data], doi:10.5281/zenodo.4382342 (files of version 10.5281/zenodo.4382343), CC BY 4.0. The specification, driver, ledger, run records and this manuscript are in the repository https://github.com/BlaineHeffron/ros-photon-sim, cited at release tag v1.0-preprint. Figures 1–3 are drawn by docs/preprint/make_figures.py from the second run's record. The reports, plans, code and outputs of the two post hoc steps of Section 4 are in results/posthoc/; code is given as study files plus a patch to a repository commit.

## 9. Use of AI agents

The specification and its amendments, the code, the analyses, the two post hoc steps and this manuscript were written and reviewed by AI agents. They worked in writer–reviewer pairs with a coordinator, roles the amendments name. The agents were Claude models from Anthropic: every non-merge commit in the repository names its model in a Co-Authored-By trailer (Claude Opus 5.5, Claude Opus 5.6 or Claude Fable 5.2). The one exception among these pairs is the reviewer of a later correction pass over this manuscript, a Codex agent from OpenAI, which the trailers do not name; that review took place outside GitHub. The author states that pull requests were also reviewed independently by a Gemini model from Google; those reviews were made outside GitHub and are not part of the public record. The author directed the work, made the decisions that the amendments record as the owner's, approved each merge, both real-data runs and the exclusion run, and takes responsibility for the content. The author did not write the specification, code or text, and did not check every number personally; the numbers were checked by reviewing agents against the records. "We" means the author together with the AI agents working under the author's direction; no AI system is an author.

## Figures

![Figure 1](figures/fig1_band.png)

**Figure 1.** Best accepted rung of the primary ladder (L1, shape fitted on run a) against the 1 h-bin means of runs a, b and c. Points: ȳ; line: C̄, the model's bin means; shaded: C̄ ± U, the band of the neglected order (Section 2.4 of the specification), not a statistical error band; it decides no test. Source: the table "Band of Section 2.4", lines 48–103 of results/2026-12-03-second-run/run.stdout.

![Figure 2](figures/fig2_rungs.png)

**Figure 2.** Sum of the held-out χ² over the two held-out runs of each ladder (b and c for the primary; a and c, a and b for the secondary), per rung, log scale. "earns" marks a rung that earned its place under the rule of spec Section 4.3. Only the ladder calibrated on run a is decisive. Source: column "Sum held out" and "Earns its place" of the rung-score table, lines 32–40 of run.stdout.

![Figure 3](figures/fig3_beta.png)

**Figure 3.** Fitted oxygen exponent β of rung L2 against the pre-specified range of T9 (iv). Primary ladder at F̂ (the verdict, line 22 of run.stdout), F− (line 118) and F+ (line 138); L2 rows of the ladders calibrated on runs b (line 37) and c (line 40), which are not decisive. Labels are rounded to four decimals. The five values come from the same data (one run's fit at three values of F, and two secondary calibrations) and are not independent; the record prints no uncertainty for any β̂. Nothing at F− or F+ is a verdict.

## References

- [Bereta2021] Bereta, M.; Teplan, M.; Chafai, D. E.; Radil, R.; Cifra, M. (2021). Biological autoluminescence as a noninvasive monitoring tool for chemical and physical modulation of oxidation in yeast cell culture. *Scientific Reports* 11(1), 328. doi:10.1038/s41598-020-79668-2.
- [Fedorova2006] Fedorova, G. F.; Trofimov, A. V.; Vasil’ev, R. F.; Veprintsev, T. L. (2006). Peroxy-radical-mediated chemiluminescence: mechanistic diversity and fundamentals for antioxidant assay. *Arkivoc* 2007(8), 163–215. doi:10.3998/ark.5550190.0008.815.
- [Feliu2019] Feliu, E.; Lax, C.; Walcher, S.; Wiuf, C. (2019). Quasi-steady state and singular perturbation reduction for reaction networks with non-interacting species. arXiv. doi:10.48550/arXiv.1908.11270. Read as arXiv:1908.11270v1; a journal version (doi:10.1137/20m1364503) was not read.
- [Furnstahl2015] Furnstahl, R. J.; Klco, N.; Phillips, D. R.; Wesolowski, S. (2015). Quantifying truncation errors in effective field theory. *Physical Review C* 92(2), 024005. doi:10.1103/PhysRevC.92.024005. Read as arXiv:1506.01343v1.
- [Oros2018] Oros, C. L.; Alves, F. (2018). Leaf wound induced ultraweak photon emission is suppressed under anoxic stress: Observations of Spathiphyllum under aerobic and anaerobic conditions using novel in vivo methodology. *PLOS ONE* 13(6), e0198962. doi:10.1371/journal.pone.0198962.
- [Pospisil2019] Pospíšil, P.; Prasad, A.; Rác, M. (2019). Mechanism of the Formation of Electronically Excited Species by Oxidative Metabolic Processes: Role of Reactive Oxygen Species. *Biomolecules* 9(7), 258. doi:10.3390/biom9070258.
- [Prasad2011] Prasad, A.; Pospíšil, P. (2011). Linoleic Acid-Induced Ultra-Weak Photon Emission from Chlamydomonas reinhardtii as a Tool for Monitoring of Lipid Peroxidation in the Cell Membranes. *PLoS ONE* 6(7), e22345. doi:10.1371/journal.pone.0022345.
- [Romodin2021] Romodin, L. A. (2021). Chemiluminescence Detection in the Study of Free-Radical Reactions. Part 1. *Acta Naturae* 13(3), 90–100. doi:10.32607/actanaturae.10912.
- [Vahalova2020data] Cifra, M.; Vahalová, P.; Červinková, K. (2020). Raw data for the paper on biological autoluminescence from yeast cells culture. Zenodo. doi:10.5281/zenodo.4382342.
- [Vahalova2021] Vahalová, P.; Červinková, K.; Cifra, M. (2021). Biological autoluminescence for assessing oxidative processes in yeast cell cultures. *Scientific Reports* 11(1), 10852. doi:10.1038/s41598-021-89753-9.
