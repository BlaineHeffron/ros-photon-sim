# Design note: a second emission model that accounts for the oxygen behaviour

Status: design note, written 2026-12-04. It is not a specification and it reports no fit. Nothing in it has been run. No file of the dataset was opened for it, and neither `run` nor `check` was run on the dataset. What the data show is taken from the published run records under [results/](../results/) and from [docs/model-spec.md](model-spec.md) as amended through Amendment 7 (Amendment 7 changes no rule). Two unpublished, post hoc reports by others are kept apart from these in Sections 1.3 and 1.4; the second was added on an instruction that reached the room while the note was being written. The registered model, and every model proposed here, is a hypothesis, not evidence. The note makes no claim about signalling, coherence or diagnostic use.

How to read this document:

- Citation keys in square brackets resolve in [references/references.bib](../references/references.bib). Claim tags such as (C83) point to rows of [evidence/claim-ledger.csv](../evidence/claim-ledger.csv), which give the passage, how much of the source was read, and how the row was checked. Tags C150 and above are rows for statements taken from the run records and the specification; their source location is a line of `results/2026-12-03-second-run/run.stdout` or a section of the specification.
- Every new symbol and every assumption carries one of the five labels of the specification: established, supported, contested, speculative, unsupported. For a mechanism the label describes the evidence that the mechanism operates **in this culture**. Where a step is established in another system (a cell-free reaction, isolated mitochondria, another organism) the text says which system, and the label for this culture is no higher than speculative unless a source measured it in yeast.
- "The record" means the second real-data run, [results/2026-12-03-second-run/](../results/2026-12-03-second-run/). Line numbers refer to its `run.stdout`. "The spec" means docs/model-spec.md. Eqs. 1–10 are the spec's; new equations here are numbered from 11.
- Three kinds of statement are kept apart and marked: **record** (copied from the record or the spec), **inference** (ours, from the record; not a result), and **post hoc** (from the unpublished synthetic check of Section 1.3 or the unpublished probe statistics of Section 1.4).
- Arithmetic on numbers of the record (a difference, a product with a threshold) is marked "our arithmetic". No statistic was computed from the data.
- Searches, queries and counts are in [evidence/search-log.md](../evidence/search-log.md), sections V1 onward.

Who did what: the v2-researcher ran the literature and dataset searches and drafted the evidence; the v2-theorist wrote the note, read each cited passage in the raw file of the source (PDF, XML or repository record) and not in the researcher's text extraction, and checked each ledger row.

## 1. What the registered model does not account for

### 1.1 From the record and the spec

Each row is a statement of the record. The last column is what the spec says the outcome means, or what the spec assumed. Nothing in this table is an interpretation of ours.

| # | Item | Value in the record | Where | What the spec says |
|---|---|---|---|---|
| 1 | Oxygen exponent, primary ladder (run a calibrates) | β̂ = −0.4576 at F̂; −0.1389 at F−; −0.8863 at F+. T9 (iv): fail at all three. | lines 22, 118, 138 | Registered range 0 ≤ β ≤ 2, "the mechanistic range of Section 2.1; a negative β, for which a rise in pO₂ lowers emission, is outside this bound" (Section 6.2, T3). A5.11: "A pass or fail of (iv) at a β̂ near 0 says little." (C150) |
| 2 | Oxygen exponent, secondary ladders | β = −0.4308 (run b calibrates); β = −0.0973 (run c calibrates) | lines 37, 40 | Secondary ladders are "reported but not decisive" (Section 4.3). (C151) |
| 3 | Oxygen rung L2, held-out score | Primary: sum 131.1586 → 136.3735, L2 does not earn its place (run b 27.5163 → 41.2619, run c 103.6423 → 95.1116). Run b calibrates: 167.5860 → 150.7405, earns (run a 62.5154 → 58.5752, run c 105.0706 → 92.1653). Run c calibrates: 280.0067 → 269.5605, earns (run a 175.4063 → 168.5364, run b 104.6004 → 101.0241). | lines 33–34, 36–37, 39–40; T9 (iii), line 21 | T9 (iii) passes. "A verdict 'L2 does not earn its place' therefore means 'β is below about 1', not 'oxygen has no effect'" (Section 4.3). The rule "cannot give a significance level" (Section 4.3). (C152) |
| 4 | Fall of χ² on the calibration run, L1 → L2 | 5.0951 (run a), 1.6375 (run b), 0.0535 (run c) | lines 34, 37, 40 | Reported as the in-sample likelihood ratio; decides nothing (Section 4.3, A1.24). (C153) |
| 5 | Held-out misfit of the best accepted rung (L1) | Primary: χ² = 27.5163 on run b (18 bins) and 103.6423 on run c (16 bins), three nuisances fitted on each; 31.9972 on the calibration run a (22 bins). Run b calibrates: 8.5393 on b; 62.5154 on a; 105.0706 on c. Run c calibrates: 34.6639 on c; 175.4063 on a; 104.6004 on b. | lines 33, 36, 39; bins from the band table, lines 48–103 | Weights use s = 0.05, "the fractional standard deviation of a 1 h-bin mean about the model" (Section 4.3). The S2 residuals have fractional RMS 0.0057 (line 5). (C154) |
| 6 | Residuals of L1 against the band of Section 2.4 | \|ȳ − C̄\| exceeds U in 10 of 56 bins (our comparison of two printed columns): run a at 1.5, 2.5, 3.5 and 11.5 h (−128.3 against U = 88.9); run b at 1.5 and 14.5 h; run c at 1.5 h (+117.1 against 1.3), 2.5 h, 15.5 h and 16.5 h (−63.4 against 39.5). | lines 48–103 | U "is used to judge whether a misfit is larger than the model's own stated ignorance" (Section 2.4). The band decides no test. (C155) |
| 7 | Sign pattern of the L1 residuals | Runs a and b: positive at 1.5 h, negative at 2.5–5.5 h, positive at 6.5–9.5 h, negative at 11.5 h (−128.3, −81.7), negative at 15.5–18.5 h. Run c: positive at 1.5–2.5 h, negative at 3.5–8.5 h, positive at 9.5–12.5 h (+184.5 at 12.5 h), negative at 13.5–16.5 h. | lines 48–103 | – (C155) |
| 8 | T5, cell-number scaling of spontaneous emission | Λ = 0.1199, 0.1550, 0.5237 for runs a, b, c (pass needs ≥ 0.85 in all three): fail. λ = 0.0509, 0.0641, 0.2153 h⁻¹. | line 15 | "If Λ < 0.85, emission grows more slowly than the cell number must. The readings are: per-cell emission falls during growth (oxygen, or the N² term through turbidity); or growth slows well before arrest (κ not small) …; or N_max of the photon runs is far below that of S4. T5 cannot choose between them." (Section 6.2). A fail was expected. (C156) |
| 9 | T6, cell-number scaling of Fenton-induced emission | q = 0.5951 (pass 0.7–1.3, fail below 0.5): inconclusive. Σ(0) = 33762.3, Σ(10⁷) = 55500, Σ(10⁸) = 119335.7 counts in 60 s. | line 16 | The pass band is "linear response between 10⁷ and 10⁸ cells mL⁻¹" (Section 6.2). Emission linear in N is an assumption of the model (Section 2.2, item 3). (C157) |
| 10 | T3, density with first-order oxygen | Ω_b = 0.1046 is not below 0.1: inconclusive. D_b = 0.8722, D_c = 0.8447, Ω_c = 0.0662. | line 13 | Ω is the largest fractional **fall** of the reading around the drop. "Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially." (Section 6.2). (C158) |
| 11 | T8, amplitude scaling of the late Fenton level | Not computable: in file d the late level lies 212.1 cps below the pre-injection baseline. | line 18 | A5.11: p of T7 "assumes that the late level returns to B". (C159) |
| 12 | T7, Fenton decay shape | Pass. The power-law form itself has χ²/dof above 2 in 10 of 12 files (0.92 to 23.1); in files g, h, k, l the fitted t_s is below 10⁻⁵ s with A of 10⁷ to 10⁸. | line 17 | The pass condition tests p and the exponential only. Section 3.4: "the decay is a source convolved with a kernel, not a kernel alone." (C160) |
| 13 | The floor F | F̂ = 76.88 cps (S2 calibration, t₀ on its bound); fits (i) and (ii) of T1 on the same file give F = 92.59 and 80.12. Band of F: 34.88 to 118.88 cps. Last-hour levels 94.4 to 130.7 cps. T13 fails at F+ (the 1 mM ascorbate file, 94.41 cps, is below 0.8 × 118.88 = 95.10, our arithmetic). | lines 5, 11, 26, 107, 141, 151 | "D and b_∞ are not separable: no dark file"; "the floor trades against T_e"; c_μ "trades against any error in F" (Section 7). (C161) |
| 14 | Dependence of the fit on F | Between F− and F+: β̂ from −0.1389 to −0.8863; ĉ_μ from 0.9536 to 1 (on bound); A_a from 61.5 cps to 0 (on bound); the L2 fall on run a from 1.9094 to 16.7692. | lines 118, 126–127, 138, 146–147 | "Nothing formed at F− or F+ is a verdict." (A5.8). (C162) |
| 15 | Transient amplitude of run a | 119.5 cps from the fit on 0.5–2 h (T5); 98.4, 18.7 and 51.2 cps in the L0, L1 and L2 calibration fits. | lines 15, 32–34 | The shape of the transient "is assumed the same in every run, with only A_r free" (Section 3.2). T2 passes (line 12). (C163) |
| 16 | Values on a bound | c_μ = 1.0000 in L1 and L2 of the ladder calibrated on run c, and in the primary ladder at F+. | lines 39–40, 146–147 | c_μ is "defined as a share with 0 and 1 as its two named ends" (Section 2.3, A1.5). (C164) |
| 17 | T1 | Fail by clause (i): a single exponential is acceptable on S2 (χ²/dof = 1.34). | line 11 | A5.11: such a fail "carries no information about the kernel". (C165) |

Outside the record, the spec lists what the model leaves out by construction and does not test: cell density was not measured in any photon run (Section 1.1, C67); the probe zero is assumed and the gain is unknown (Section 2.3); "Oxygen is consumed by the cells, so the reading is partly an effect of the state the model is trying to explain" (Section 7); the spectrum is one broadband channel (Section 5.3); absorption and scattering by the culture are "part of the neglected N² term" (Section 5.3); the store, the N² term, a_h, χ, the limiting resource, and proton-motive force are listed as not identifiable (Section 7). (C166)

### 1.2 What we read from these items (inference, not result)

1. **The oxygen term is small in sample and unstable out of sample.** The largest fall of χ² that β buys on its own calibration run is 5.1 (item 4), below the 9 that the rule asks of a held-out sum. Yet the held-out sums move by +5.2, −16.8 and −10.4 (item 3). A parameter that changes the calibration fit by 0.05 (run c) and a held-out sum by 10 is acting through directions of the shape that the calibration run barely constrains: μ₀ and κ move with β in every ladder (lines 33–34, 36–37, 39–40). The rung decisions in the secondary ladders therefore do not show that the probe reading carries information about emission. They show that the held-out score is sensitive to small shape changes.
2. **The misfit is structured, and partly shared between runs.** s = 0.05 is about nine times the scatter of S2 about its own fit (item 5), and still the held-out χ² of the accepted rung is 27.5 to 175.4 on 16 to 22 bins. The residuals of runs a and b have the same sign in most bins (item 7), which noise would not give. In the last hours before the drop the model lies above the data in runs a and b (11.5 h) and below them in run c (12.5 h). T5 says the same thing in another way: in its window, from 3 h to 0.5 h before the drop, the logarithmic slope is 0.05 and 0.06 h⁻¹ in runs a and b and 0.22 h⁻¹ in run c (item 8), while the ladder fits μ₀ near 0.3 h⁻¹ with small κ. Runs a and b level off before they drop; run c does not. One shape with per-run amplitude and timing cannot hold both.
3. **The exponent is entangled with the floor.** β̂ changes sixfold across the band of F (item 14), and at F+ the growth-coupled share and the transient both sit on a bound. The floor enters most where the net signal is smallest, which is after the drop (the last-hour levels lie about 20 to 55 cps above F̂, our arithmetic from item 13) and in the first hours. This suggests, and does not show, that β̂ is set largely by the low-signal parts of the run and not by the hours around the peak.
4. **The sign is the same in three calibrations, and this by itself decides little.** The three ladders use the same three runs. If the residual structure of item 7 and the probe curves are each reproducible between runs, a regression of one on the other gives the same sign every time, whether or not oxygen acts on emission (candidate f, Section 2).
5. **Two registered statements about cell number failed or did not pass** (items 8, 9). Both are about linearity in N. Neither is about oxygen, but any term that makes emission sub-linear in N during growth competes with an oxygen term for the same residuals.

### 1.3 What the synthetic check adds (post hoc, unpublished)

Source: `REPORT.md` of a synthetic study made after the second run's output had been seen, held in a local scratch directory and not published. Its own heading reads "post hoc: chosen after the second run's output was seen", and it "changes no registered verdict". It uses the repository's generator, under which the model is exactly true. We read the report; we did not rerun it. Every number below is a frequency under a stated synthetic truth. None says what the real exponent is. (C167)

- With the generator's default probe (independent fluctuation of the probe per 1 h bin, SD 0.1) and true β = 0, β̂ from run a has SD 0.26 and falls at or below −0.4576 in 17 of 300 replicates. With that fluctuation at SD 0.03 and at 0, the SD of β̂ is 0.88 and 1.70 and the same event occurs in 28 and 34 of 100. How much the real probe varies independently of growth is not measured. Whether −0.46 can be told from 0 therefore depends on a quantity nobody has.
- The whole recorded pattern (L1 earns in three ladders, L2 not in the primary and yes in both secondary, three negative exponents) occurred in 0 of 300 replicates at β = 0 and in 22 of 300 at β = −0.4576, at probe SD 0.1 only. The report states that the contrast "is therefore a statement at w = 0.1, and it is not known for a less independent probe".
- "The real held-out χ² values are several times what noise at s = 0.05 gives, so the real misfit is structured, and the frequencies of 'earns its place' do not carry over to the real runs, in either direction."
- The generator does not reproduce how the real β̂ moved with F: the record's difference between F+ and F− is −0.7474, and no replicate under either truth reached it (0 of 100, and 0 of 35 in the band row of the record).
- The report could not reproduce the spec's collinearity figure for run b (0.9) under any arm (about 0.25), and says the definitions may differ.

What this adds to Section 1.2: points 1 to 3 there are consistent with it, and it supplies one thing the record cannot, namely that the power of any test of β on these files is set by the probe's independent variation. It does not show that the real exponent is negative, and it does not show that it is zero. Section 1.4 qualifies these frequencies: the probe of this study's generator turned out not to resemble the real one.

### 1.4 What a look at the probe files adds (post hoc, unpublished)

Source: `REPORT.md` of a second study by another team ("probe-w"), dated 2026-12-04, held in a local scratch directory and not published. It reached us through the room after Sections 1 to 8 of this note had been drafted, with the statement that the owner had authorised it. Its heading reads "post hoc: chosen after the second run's output was seen", and it says of itself that it "changes no registered verdict and is not a test". We read the report in full and its output file `out/real.txt`; we did not read its plan or its code, and we opened no dataset file. (C171)

What was looked at, by the report's own account: a program opened the three probe files of Fig. 4a once and computed three statistics per run that a plan had fixed beforehand. "No pO₂ value, time, hourly mean, second difference, bin value or Jacobian column of the real series was printed, plotted or looked at." No photon file was opened.

| Statistic (as the report defines it) | Run a | Run b | Run c |
|---|---|---|---|
| Ŵ: hour-scale fluctuation of ln pO₂, from second differences of hourly means | 0.020 | 0.035 | 0.029 |
| K: the "collinearity" statistic of the synthetic check of Section 1.3 | −0.47 | −0.36 | −0.61 |
| σ_lin: linearised SD that β̂ of L2 would have with this probe, under the generator's noise and a true β of 0 | 0.19 | 0.26 | 0.36 |

- Read by Ŵ, the real probes lie near the synthetic arms with a fluctuation of 0 to 0.03. Read by σ_lin, they lie near 0.09 to 0.14. "The two placements disagree" in all three runs.
- The report concludes: "The generator's probe (a smooth part that returns to 1, times an hourly fluctuation) does not describe the real probe."
- K is negative in all three runs and does not reproduce the spec's 0.5, 0.9 and 0, for which, the report notes, the spec "records no definition".
- The report states that "σ_lin is not an error bar for −0.4576": it is a first-order property under a simulator whose model is exactly true, and the real misfit is structured.

What this adds, and what it takes away (inference, ours):

1. The frequencies of Section 1.3 were made with a probe unlike the real one. None of its arms can be read as "the case of the real probe", and the statement there that the power of a test of β "depends on a quantity nobody has" is superseded: the hour-scale fluctuation has now been measured, and it is not the quantity that matters.
2. A probe whose hour-scale independent part is small can constrain an exponent only through its slow course, where that course differs from every curve the other parameters can produce. The report does not say this and looked at no value of the series. It is consistent with what the spec's exposure section already gives: in run a the readings lie between 67 and 103 before the drop and reach 30 in the run (C168), a fall by more than half that a dip returning to 1 does not have.
3. So the information on the exponent appears to lie in the slow part of the reading. That is the part most likely to be shared between runs, most exposed to a drifting probe, and most easily confused with any other slow process in the culture. Section 3.9 says what each candidate predicts for it.

Nothing in this section says that the real exponent is or is not zero.

## 2. Candidate explanations of the oxygen behaviour

### 2.0 What is to be explained, and how the labels are used

Three things in the record concern oxygen: the fitted exponent is negative in all three calibrations and at both ends of the band of F (items 1, 2); the term lowers the held-out score in the primary ladder and raises it past the threshold in the other two (item 3); and its size moves sixfold with the floor (item 14). The authors add a description of the mean pO₂ curve: it falls, rises from about 6–7 h, falls again from about 10 h (C71) and rises slightly at the drop (C109, C28). None of this establishes that oxygen acts on the emission (Section 1.2), so "the oxygen behaviour" below means these facts and not an effect.

Each candidate gets two labels. The first is for the general mechanism, with the tags of the passages that carry it and how much of each source was read. The second is for the mechanism **as the explanation in this culture**, and it is the one carried into Sections 3 and 7. Only (f), and the half of (a) that concerns the reading alone, reach "supported" for this culture, because nothing was measured in the bioreactor runs beyond counts, pH, temperature and an uncalibrated oxygen reading (C67, C70, C73). Each block ends with what cuts against the candidate. Searches and their yields are in [evidence/search-log.md](../evidence/search-log.md), sections V1 and V2.

### 2.1 (a) The probe reading is an effect of the cells' oxygen uptake

**Mechanism.** The vessel is aerated at a constant rate, so the dissolved oxygen is set by a balance between transfer from the gas and uptake by the culture. The reading falls when uptake rises and carries no independent information about the cells. If emission also follows uptake, emission and reading move in opposite directions, and a model that uses the reading as a regressor returns a negative exponent with no action of oxygen on emission (Eq. 14).

| Statement | Label | Tags | Read |
|---|---|---|---|
| In a well-mixed stirred tank, dC/dt = k_La·(C_s − C) − OUR | established | C137 | two papers in full |
| Measured k_La in two other bench stirred tanks at 1 vvm: 18 h⁻¹ at 100 rpm and 49 h⁻¹ at 300 rpm (2 L), 82 h⁻¹ at 450 rpm (1 L) | supported; other vessels | C138 | full text |
| In 250 mL batch cultures of another yeast (*Scheffersomyces stipitis*) a dissolved-oxygen balance had to be added to a kinetic model to capture the oxygen levels and the switch of metabolism | supported; other species | C139 | full text |
| The vessel here: 750 mL, stirred at 180 rpm, bubbled with air at about 1 L min⁻¹ | established | C69 | full text |
| The authors of the dataset attribute the pO₂ course to air supply against consumption, and its fall from about 10 h to the likely onset of respiration | established as their account | C71 | full text |
| In glucose-limited chemostats of *S. cerevisiae*, specific oxygen uptake rises with growth rate while metabolism is oxidative and stays about constant once fermentation sets in | supported; a review, primary source not read; chemostat, not batch | C140 | full text |
| The ceiling of specific oxygen uptake in such chemostats is given as 12 mmol g⁻¹ h⁻¹ in one abstract and 5.5 to 6.0 in another, and whether fermentation sets in because respiratory capacity is limited is disputed | contested | C181, C182, C183, C184 | abstracts only |
| In an aerobic glucose batch of *S. cerevisiae* (4 L, 600 rpm, 1 L min⁻¹ air), the end of the batch, when glucose and the overflow products were used up, was indicated by "a sharp increase in dissolved oxygen" | supported; a Methods statement, no trace shown; it marks the end of all uptake, not the diauxic shift | C180 | Methods and introduction |
| Antifoam can lower k_La at low concentration and raise it at higher ones; k_La also depends on viscosity, organisms and their by-products | supported; a review, qualitative | C188 | one section |
| In yeast suspensions the oxygen consumption rate fell as glucose rose from 3 to 20 g L⁻¹, and delayed luminescence correlated with it (r = 0.65) | supported; delayed, not spontaneous, emission | C141 | full text |
| In a peroxidase reaction that makes triplet acetone, the light follows the oxygen uptake rate | supported; cell-free | C101 | full text |
| Emission needs oxygen: none from yeast grown anaerobically; in *E. coli* under nitrogen it fell to the level of sterile medium in 30 min | supported | C95–C97, C143, C08 | abstracts only |
| The same laboratory made one simultaneous record of dissolved oxygen and emission in a growing yeast culture and called the relation rather complex; the data are not open | established | C79 | Methods and Results passages |

**For this culture**, the two halves stand differently.

*The reading is an effect of uptake: supported.* The balance is established, the supply was held constant (C69), and the authors read their own curve this way (C71). With k_La as in the other vessels, 1/k_La is 0.7 to 3.3 min (our arithmetic on C138), so the reading would follow uptake within minutes. Unsupported: the k_La of this vessel, which was not found in 61 screened records (C145); its constancy as the medium changes, since the vessel held antifoam (C69), antifoam and by-products change k_La (C188), and no k_La figures with ethanol or polypropylene glycol were found in 111 screened records (C189); the saturation reading; and the first ten hours of the curve, where the reading falls and rises for reasons the authors call "enigmatic" and do not attribute to the cells (C71). No documented explanation of a rise of dissolved oxygen during exponential growth at constant gas flow and stirring was found in 61 screened records (C189). Nor was a full dissolved-oxygen trace of an aerobic glucose batch found, with the rise at glucose exhaustion and a second fall on ethanol, in 78 screened records (C189): the course that Eq. 15 assumes after the drop is our construction from the balance, not a documented one. Oxygen uptake per cell in batch growth on glucose and after the shift was not found as a number either, in 138 and 25 screened records (C145, C189); only chemostat values exist, and they disagree (C181, C182).

*Emission follows uptake: speculative.* No source that measures spontaneous emission together with oxygen uptake or respiration in the same cells was found in 146 screened records, and none with graded oxygen in cultured cells in 63 (C145).

**What cuts against it.** Respiratory-deficient mutants of *S. cerevisiae* emitted as much visible light as normal yeast or more (C98, C142), and the authors of that work concluded that the emission does not arise from the fermentative or respiratory pathways (C96); these are abstracts only. The recorded exponent is far smaller than proportionality to total uptake would give unless the deficit was above one half (Section 3.1). What the literature shows is emission rising with the availability of oxygen, in all-or-none comparisons; none of the 12 sources read for (a) reports a negative dependence of emission on a dissolved-oxygen reading; this was not searched for as a separate query (C145). That is a reason to read a negative exponent as "effect, not cause", and it is no evidence that emission follows uptake.

### 2.2 (b) The source of reactive oxygen changes between fermenting and respiring cells

**Mechanism.** On glucose the cells ferment and respiration is repressed. The emission of the growth phase comes from a source linked to growth and not to the respiratory chain. When glucose runs out, growth stops, that source stops with it, and emission drops. Respiration is then induced over hours and a second, respiratory source grows. The authors of the dataset propose the first half in words: the drop "could be caused by internal changes related with the initiation of respiration" (C109, C68).

| Statement | Label | Tags | Read |
|---|---|---|---|
| The diauxic shift is a switch from fermentation to respiration, with a large change of gene expression and expansion of the mitochondria | supported | C125 | named sections |
| Fermenting cells (2–4 % glucose) had a poorly developed mitochondrial network and four times less ATP than cells on glycerol | supported | C122 | full text |
| Which carbon source gives more reactive oxygen depends on the probe: dihydroethidium about 40 % higher on 2–4 % glucose than on glycerol; H₂DCF-DA 17–27 % lower | contested, within one paper | C119, C120, C123 | full text |
| A source outside the mitochondria exists: the NADPH oxidase Yno1 in the endoplasmic reticulum; its activity did not differ between glucose and glycerol | supported | C128, C121 | abstract only; full text |
| Across the shift in a glucose batch, a peroxide-sensitive probe rose sharply from the shift onward and superoxide probes did not; antimycin A lowered the signal after the shift | supported; one study, probe not specific | C124, C125 | named sections |
| Superoxide detected by dihydroethidium declines after the exponential phase and accumulates over days in the stationary phase | supported; days, not hours | C126 | named sections |
| The defences change with glucose as well: the cytosolic catalase gives 60–80 % of catalase activity in glucose-rich medium, and the authors suggest the other catalase is more tightly glucose-repressed | supported; one time point | C127, C130 | named sections; abstract |
| Respiratory-deficient mutants emit as much or more than normal yeast | supported | C98, C142 | abstracts only |

**For this culture: speculative.** No reactive oxygen species, enzyme activity or oxygen uptake was measured in the bioreactor runs, and the time of the shift is taken by the authors from growth curves in a microplate, not from the vessel (C72). Not found (C131): oxygen uptake per cell before and after the shift in open full text, in 82 screened records; catalase, superoxide dismutase or glutathione as a time course across the shift, in 68. A measured split between mitochondrial and other sources in fermenting yeast is not stated in the 7 sources read for (b) and was not searched for separately.

**What cuts against it.** Where reactive oxygen was followed across the shift it rose, by the one probe that changed, and no fall is reported in the sections read (C124). So "emission drops because reactive oxygen drops" has no support. (b) needs the emitting chemistry to be tied to growth and not to the total of reactive oxygen, which is the hypothesis already in Eq. 2 (C68). The mutant results cut two ways: they fit a growth-phase source outside the respiratory chain and they speak against a respiratory source afterwards (C98, C142, C96). The bright late periods that Quickenden and Tilbury report come much later in the stationary phase (C96) and are not the slow rise in the hours after the drop.

### 2.3 (c) Optical effects: turbidity and self-absorption

**Mechanism.** The culture scatters and absorbs part of its own emission, more as it thickens, so counts per emitted photon fall with density. Detected emission then rises more slowly than cell number, and the fitted growth law or the oxygen term takes up the difference.

| Statement | Label | Tags | Read |
|---|---|---|---|
| In suspensions of microbial cells most of the loss of transmitted light is scattering, not absorption | supported (a literature summary, not a measurement) | C89 | full text |
| For *Saccharomyces*, optical density is proportional to cell count only at low density, "typically OD 600 up to 0.1", and rises more slowly above it | supported | C90 | full text |
| With multiple scattering, optical density is expected to depend on cell number parabolically; bacteria and yeast scatter mostly at small angles | supported (data are *E. coli*) | C91 | Introduction and first Results sections |
| Complex media with cell or protein hydrolysate absorb between 350 and 550 nm, the band assigned to triplet carbonyls | supported (YPD itself is not named) | C92, C02 | full text |
| The authors of the dataset name "absorption or scattering in the sample" among the things that lower detected counts, in general terms; they measured no attenuation | established as their statement | C93 | full text |
| In the Fenton dish, emission is lower at 10⁹ than at 10⁸ cells mL⁻¹; the authors believe turbidity and faster sedimentation keep oxygen and reagents from the lower layers | established as their belief; the cause is speculative | C76 | full text |

**For this culture: speculative.** No optical path, geometry or density is given for the bioreactor (C67, C69, C73). Not found (C113): a measurement of how detected spontaneous emission scales with density in a stirred, aerated yeast culture, or an inner-filter measurement for yeast, in 172 screened records; the dependence of the turbidity of a *S. cerevisiae* suspension on wavelength over 300–650 nm, in 115; an absorbance spectrum of YPD or its components over that range, in 170. For the bioluminescence of dense *E. coli* cultures the effect is documented: the cells absorb and scatter their own light and the signal becomes nonlinear in density (C112; bacteria, one abstract and second-hand numbers).

**What cuts against it.** Scattering alone redirects photons and need not remove them; the loss depends on absorption and on a geometry that is not described. Density does not fall at the shift, so optics cannot make the drop. The authors' own account of the 10⁹ result is access of oxygen and reagents, not loss of light (C76). And attenuation has the wrong sign to produce a negative exponent (Section 3.3).

### 2.4 (d) Probe artefacts: zero, drift, response time, calibration

**Mechanism.** The reading is not the oxygen level. A zero offset, a drifting gain, a slow response or a dependence on flow at the membrane distorts o_r(t), and the exponent fitted to a distorted regressor is distorted with it.

| Statement | Label | Tags | Read |
|---|---|---|---|
| A polarographic electrode consumes oxygen; its current is smaller in stagnant than in agitated solution | established | C80 | manual in full (English part); review in full |
| Slope and zero of such a sensor change with electrolyte consumption, membrane exchange and sterilisation; electrochemical probes drift and foul | established (no magnitudes) | C82, C85 | manual; reviews in full |
| A one-point calibration fixes the slope only; the manufacturer calls an incorrect zero "a frequent source of measurement error" and specifies a residual signal below 0.1 % of air for that sensor | established for that sensor | C83 | manual |
| The current follows oxygen partial pressure, not concentration; a reading in per cent is relative to the calibration point | established | C84 | manual; brochure in full |
| Two probes for which a figure was found respond within tens of seconds (98 % in under 90 s; a time constant of 49.6 s) | supported; neither is known to be the probe used | C81 | manual; paper in full |
| The maker's brochure for this bioreactor line lists a reusable polarographic probe and a single-use optical patch | established as a statement of the brochure (undated) | C88 | brochure in full |
| Optical sensors consume no oxygen and have their own faults (photobleaching, fouling, cross-sensitivities) | supported | C87 | reviews; one skimmed |
| An effect of antifoam on the reading | speculative: one second-hand sentence about a microelectrode array; no primary study found in 23 screened records (C106) | C86 | review in full |

**For this culture: unsupported.** The paper says only that pO₂ was measured by the "original probes included in the bioreactor" (C70). Type, calibration, zero and units are not stated, and the reading is in arbitrary units on a scale that differs between runs (C67, C168). That an artefact of some size exists is likely on general grounds; that it accounts for the exponent has no evidence for or against.

**What cuts against it.** Response times of tens of seconds are nothing against 1 h bins, so a slow probe is not a candidate here. A zero offset rescales the exponent and cannot change its sign (Section 3.4). The residual signal specified for one sensor is 0.1 % of air (C83), far below what would matter, if that class of sensor was used and calibrated. What remains is drift over 20 h, of unknown size, and a drift is a slow trend that the fit cannot tell from a trend in the cells.

### 2.5 (e) The emitter mix or spectrum changes at the shift

**Mechanism.** Growing and arrested cells emit with different spectra. The detector counts between 300 and 650 nm, so a move of emission towards the red lowers the counts without lowering the number of photons, and the fitted shares of the two phases mix yield with detection.

| Statement | Label | Tags | Read |
|---|---|---|---|
| Band assignments: triplet carbonyls 350–550 nm; singlet-oxygen dimol 634 and 703 nm, monomol 1270 nm | established as the field's assignments | C02 | named sections; reviews |
| The module used covers 300–650 nm and so misses the 703 and 1270 nm bands; no filter was used | established | C50, C73 | full text |
| With edge filters and the same module type, spontaneous emission of *S. cerevisiae* was detected from 450 to 600 nm; the authors match 450–550 nm to triplet carbonyls and 550–600 nm to no known emitter | supported | C94 | abstract only |
| Oxygenated stationary-phase cultures of *S. cerevisiae* emit mostly above 450 nm; the authors attribute a blue-green part to excited carbonyls and a more intense red part to singlet-oxygen dimers | supported | C95 | abstract only |
| In *S. cerevisiae* batch culture four periods of emission were reported, two of them late in the stationary phase and several times brighter than the first two | supported | C96 | abstract only |
| In *Candida utilis* the exponential-phase emission had an ultraviolet band (270–390 nm) and a visible band (450–620 nm) | supported, another genus | C97 | abstract only |
| Dimol emission is second order in singlet oxygen, so its weight should grow with the flux of reactive oxygen | supported as a kinetic expectation; not a measurement | C104 | located passages; full text |

**For this culture: speculative.** There is one broadband channel and no spectral information in any file (C73). Every yeast spectrum above was read as an abstract only: no open full text of the Quickenden or Tilbury papers or of [Nerudova2015] was found in 86 screened records, and the 1976 paper on the spectrum during growth has no abstract in any index searched, so its content is unknown (C116). A measured dependence of the emitter mix on oxygen in cells was not found in 85 screened records (search log V2-ce).

**What cuts against it.** The abstracts describe a red component in the *stationary* phase and say nothing of a change within hours of glucose exhaustion. The setups differ from the dataset's (one detector there was sensitive between 200 and 600 nm, C96), so no count rate transfers. And a spectral shift does not by itself involve oxygen: (e) bears on the exponent only through (g).

### 2.6 (f) No oxygen effect: the negative exponent absorbs a misfit of the growth curve

**Mechanism.** The registered model misfits the runs in a structured way. The probe curve is one more smooth regressor, correlated with the growth curve, and a free exponent on it takes whatever sign reduces the misfit.

| Statement | Label | Tags | Source |
|---|---|---|---|
| The held-out χ² of L1 is 1.5 to 8 times its number of bins (our arithmetic on item 5), and the residuals exceed the model's own band in 10 of 56 bins, with a pattern partly shared between runs | established (record) | C154, C155 | run.stdout |
| The exponent moves from −0.14 to −0.89 across the band of F, and the calibration χ² falls by 5.1, 1.6 and 0.05 when it is added | established (record) | C150, C153, C162 | run.stdout |
| With the model exactly true and a true exponent of 0, a synthetic study finds an exponent at or below the recorded one in 17 of 300 to 34 of 100 replicates, depending on how independent the probe is | supported: one study, post hoc, unpublished | C167 | report read in full; code not read, not rerun |

**For this culture: supported**, as the explanation that needs no new assumption. It is the null against which every other candidate has to be tested, and nothing in the record excludes it.

**What cuts against it.** In the synthetic study the whole recorded pattern occurred in 0 of 300 replicates at a true exponent of 0 and in 22 of 300 at the recorded one (C167). The study's generator has no structured misfit, and its own report says that these frequencies "do not carry over to the real runs, in either direction", so this is weak. The same sign in three calibrations is weaker still, since the three share their runs (Section 1.2, point 4).

### 2.7 (g) Oxygen quenches the visible emitter (added candidate)

**Mechanism.** The emitter in the detector's band is an excited triplet carbonyl. Ground-state oxygen quenches triplets, here by taking the energy and becoming singlet oxygen, which emits at 634, 703 and 1270 nm; only the first of these lies inside the band (C02, C50). More oxygen then means fewer visible photons per emitter formed. This step is missing from the scheme behind the registered range 0 ≤ β ≤ 2.

| Statement | Label | Tags | Read |
|---|---|---|---|
| Triplet carbonyls can transfer their energy to O₂, forming singlet oxygen | established | C01, C06, C104 | named sections; full text |
| Purging pure O₂ into a thermolysing dioxetane (in CCl₄, 70 °C) lowered the UV-visible light; the authors attribute this to energy transfer from triplet acetone to oxygen | supported: one step, no titration, no water, no cells | C99 | full text |
| Two aromatic ketone triplets in aerated buffered water lived 1.588 and 2.153 µs, against 10.93 and 15.54 µs without oxygen | established for those ketones | C100 | full text (accepted manuscript) |
| Triplet acetone in air-equilibrated water is taken as living 1.2 µs | supported: a value cited from earlier work, not measured there | C101 | full text |

From C100, the fraction of those free triplets that oxygen quenches in air-saturated water is 1 − 1.588/10.93 = 0.85 and 1 − 2.153/15.54 = 0.86 (our arithmetic). This is the quantity f_q of Section 3.7 for two aromatic ketones in buffer. In a cell other quenchers compete, so f_q there is smaller by an unknown factor.

**For this culture: speculative**, and post hoc (Section 3.7). Not found: a rate constant for quenching of triplet acetone or another named ketone triplet by oxygen in an open copy, in 90 screened records; the lifetime of triplet acetone without oxygen, in 34; visible chemiluminescence against a graded oxygen series showing a fall at high oxygen, in 67 (C118). No source read reports emission of cells against graded oxygen at all (C09).

**What cuts against it.** Oxygen is also a reactant in forming the emitter (C102), and where a preparation was compared with and without oxygen the light needed oxygen: perfused liver, tissue homogenates on oxygenation (C103, C08), and yeast, whose cultures gave no detectable emission when grown anaerobically (C95, C96, C97; abstracts only). In a peroxidase system the light followed the oxygen uptake rate, and no fall at higher oxygen is reported (C101). So over the range from none to air the net dependence is positive, and (g) can hold only as a local slope near air saturation, where formation is no longer limited by oxygen. Whether the vessel was in that range is not known. By the bound of Section 3.7 it cannot be the cause of the drop.

## 3. The smallest change to Eqs. 1–3 for each candidate

Section 2 gives each mechanism and its evidence. This section gives, for each, the change to the equations, every new symbol with units and label, whether the new parameters are identifiable from the existing dataset, what a synthetic study would have to show before the term is fitted, and a prediction that separates it from the others. The identifiability arguments are structural: they are derived from the equations and from numbers of the record, and nothing was fitted or simulated for this note.

### 3.0 Notation shared by the candidates: the oxygen balance of the vessel

```
dO/dt = k_La·(O* − O) − Q(t)                                                  (11)

p_r(t) = g_r·O(t) + z_r                                                        (12)

d_r(t) ≡ 1 − [p_r(t) − z_r] / [p*_r − z_r] = Q_r(t) / (k_La·O*)     when Q changes slowly against 1/k_La     (13)
```

| Symbol | Meaning | Units | Label | Source |
|---|---|---|---|---|
| O(t) | dissolved oxygen in the liquid | mol L⁻¹ | – | hidden; the probe reads it up to gain and zero |
| O* | dissolved oxygen in equilibrium with the inlet gas | mol L⁻¹ | established as a quantity (C137); constant during a run: supported (air throughout, 30 °C: C69) | not given in Methods |
| k_La | volumetric gas–liquid transfer coefficient | h⁻¹ | established as the standard description of an aerated stirred vessel (C137); 18 to 82 h⁻¹ in two other bench vessels (C138); its value in this vessel and its constancy over a run: unsupported (not measured, not found: C145; stirring and gas flow were held constant, C69) | not given in Methods |
| Q(t) | oxygen uptake rate of the culture per volume, cells plus any chemical sink of the medium | mol L⁻¹ h⁻¹ | – | hidden |
| g_r, z_r | gain and zero of the probe in run r | a.u. per mol L⁻¹; a.u. | unsupported: Methods state neither (C70). The spec assumes z_r = 0 (Section 2.3). | not given |
| p*_r | reading at zero uptake, g_r·O* + z_r | a.u. | unsupported: no calibration is stated (C70) | not given |
| d_r(t) | oxygen deficit: the fraction of the saturation reading removed by uptake | – | follows from Eqs. 11–12 | derived |
| τ_O | 1/k_La plus the response time of the probe: the lag of the reading behind a step in Q | h | speculative for this vessel; a few minutes if k_La and the probe are like those of C138 and C81 (our arithmetic) | not given |

Eq. 13 is the content of candidate (a) in one line: where the supply does not limit uptake, the reading is a decreasing function of the uptake rate and carries no other information about the cells. The authors describe the same balance in words (C71).

**A first-order equivalence (derived here; ours).** With z_r = 0, the spec's regressor is o_r = p_r/p_r,ref = (1 − d_r)/(1 − d_r,ref), so

```
o_r^β = [ (1 − d_r)/(1 − d_r,ref) ]^β ≈ exp[ −β·(d_r − d_r,ref) ]        for small d_r          (14)
```

To first order in the deficit, rung L2 with a negative β **is** a model in which emission rises with the uptake rate, with coefficient −β. The registered rung cannot tell "the level acts on emission with a negative exponent" from "uptake acts on emission with a positive one". They are one equation. Only an intervention that breaks Eq. 13, a change of supply at fixed uptake or of uptake at fixed supply, separates them (Section 4). This holds for candidates (a) and (g) below and is the main structural result of this note.

### 3.1 (a) Emission follows uptake, and the probe is an effect

Two forms. The first is the smallest change to Eq. 2; the second is the form with content, and is the basis of the recommended design (Section 7).

**(a-i) Uptake in place of level.**

```
σ_r(t) = G_r · u_r(t) · [ (1 − c_μ) + c_μ·φ_r(t) ] · [ d_r(t)/d_r,ref ]^γ ,     d_r = 1 − p_r/p*_r          (2a)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| γ | ∂ln σ/∂ln(uptake) at fixed growth state | – | speculative | fitted; 0 in the rungs below |
| p*_r | reading at zero uptake | a.u. | unsupported (C70) | not identifiable from photons; would have to be fixed by a rule, for example the largest reading of the run, which assumes that uptake is negligible at some time (unsupported) |
| d_r,ref | deficit averaged over the reference window | – | – | computed from the probe file |

*Identifiable?* Locally γ·δln d = −γ·[(1 − d)/d]·δln o, so the 1 h bins constrain one combination, β_eff = −γ·(1 − d)/d. γ and p*_r are not separately identifiable from the photon files: a different p*_r is absorbed by a different γ. With p*_r fixed by rule, γ is identifiable exactly as far as β is, that is, only through the part of the probe curve that μ₀, κ, c_μ, t_½, A_r and G_r cannot imitate (Section 3.6). The zero offset drops out of the numerator of d_r but not out of its denominator. The form therefore trades the spec's unsupported assumption (zero correct, gain unknown) for another (saturation reading known).

*One thing the size of β̂ already says (inference, conditional on p*_r).* If emission were proportional to total uptake (γ = 1), the L2 exponent would be near −(1 − d)/d: about −9 at a deficit of 10 %, −2.3 at 30 %, −1 at 50 % (our arithmetic). The record has −0.10 to −0.89 (items 1, 2, 14 of Section 1.1). Unless the deficit before the drop was above one half, which would put p*_r far above the largest readings (103 and 101 a.u. in runs a and c, spec Section A; C168), emission is not simply proportional to total oxygen uptake. An uptake-following share, if there is one, is a minor part of the growth-phase signal.

*A synthetic study would have to show:* the spread of γ̂ under γ = 0 with probe curves as collinear with growth as the real ones (a bracket over the probe's independent variation, as in Section 1.3, or a declared look at the probe files); that (2a) and L2, fitted to one synthetic truth, are not told apart by the rule of Section 4.3, so that nobody reads a preference for either form as a finding; and the shift of γ̂ when p*_r is mis-set by ±10 %.

*Separating prediction.* A step in supply at fixed cell state (inlet oxygen fraction, or stirring speed) moves the reading within a few τ_O and leaves emission unchanged, as long as uptake is not limited. A step in uptake at fixed supply moves emission and reading in opposite directions, emission first by about τ_O. Candidate (g) predicts the reverse of the first statement.

**(a-ii) The probe as a second output.** Leave Eq. 2 without any oxygen factor and add an equation that predicts the reading from the same latent state:

```
τ_O · dp_r/dt = p*_r · [ 1 − Γ_r·q_r(t) ] − p_r(t) ,     q_r(t) = u_r(t)·[ φ_r(t) + χ·ρ_r(t) ]          (15)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| q_r(t) | oxygen uptake of the culture relative to its value at u = 1, φ = 1 | – | speculative as a function of the latent state | Eq. 15 |
| Γ_r | deficit that fermenting cells would cause at u = 1 | – | speculative | fitted per run; lumps N_max, per-cell uptake, k_La and O* |
| χ | oxygen uptake per cell of glucose-exhausted, respiring cells relative to glucose-growing cells | – | speculative. That it exceeds 1 is suggested by lower oxygen consumption at high glucose (C141) and by the poorly developed mitochondria of fermenting cells (C122); no number for a batch culture before and after the shift was found (C131, C145, C189) | fitted, shared between runs |
| ρ_r(t) | respiratory activity of the cells, 0 on glucose, 1 when fully adapted | – | speculative | Eq. 16, Section 3.2 |

*Identifiable?* Partly, and only late in a run. Γ_r·u_r is small while the culture is thin: u_r is a few per cent or less for most of the rise if growth is near-exponential from the inoculum, and by the authors' own account the fall "that starts after 10 h" is the part of the trace they attribute to cellular respiration (C71). Before that the reading moves for reasons Eq. 15 does not contain (C71: the authors call it "enigmatic" and suggest autoxidation of the medium). So Eq. 15 is expected to fail on the first ten hours, and this is known at figure level before any fit. From about 3 h before the drop to the end, the reading should show three things that the photon files also constrain: when uptake by fermenting cells stops (t_½,r and κ), how fast (κ against τ_O), and how respiration then rises (χ, ρ_r). p*_r and Γ_r are not separable from each other without a zero-uptake reading in the same window, so only their product with the change of q_r is constrained. χ is identified as the ratio of the late deficit to the deficit just before the drop, if k_La did not change.

*A synthetic study would have to show:* that adding the probe likelihood over the late window reduces the error of t_½,r and κ against photons alone; that a drift of the probe of a few per cent per day, or a 20 % change of k_La at the shift, does not move c_μ; what probe noise level makes the probe term dominate the photon term, since the probe has 12 samples per photon bin; and that the model rejects a synthetic truth in which the reading does not respond to the shift.

*Separating prediction, available in the existing files and not yet computed:* the time at which the reading turns upward lies within 0.25 h + τ_O of t_d in each run, and never before it; the fractional rise of the reading at the shift is the same multiple of the pre-drop deficit in every run. Candidate (f) predicts no fixed order and no fixed ratio.

### 3.2 (b) Two sources: growth-linked before the shift, respiratory after

```
σ_r(t) = G_r · u_r(t) · [ c_μ·φ_r(t) + (1 − c_μ)·ρ_r(t) ]                    (2b)

τ_ρ · dρ_r/dt = [ 1 − φ_r(t) ] − ρ_r(t) ,     ρ_r(0) = 0                       (16)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| ρ_r(t) | respiratory activity relative to fully adapted cells | – | speculative as a single first-order variable; that respiration is low on glucose and takes over after its exhaustion is supported for *S. cerevisiae* (C122, C125, C141) | Eq. 16 |
| τ_ρ | time for respiration to become established after growth on glucose stops | h | speculative | fitted, shared between runs |
| c_μ | as in the spec, now the share of the pre-shift, growth-linked source | – | speculative (C68) | fitted |

For τ_ρ → 0, ρ = 1 − φ and Eq. 2b is Eq. 2 with G and c_μ relabelled (G′ = G·c_μ, c′ = (2c_μ − 1)/c_μ, valid for c_μ ≥ 1/2), so L1 is nested and a ladder can be built on it. Emission of the arrested culture is then no longer a constant share of a constant density. It follows respiration.

*How it would produce a negative exponent.* After the drop, respiration rises (ρ), the reading falls (Eq. 15), and under (b) emission rises with ρ. L2 has no ρ and can follow a slow post-drop rise only through o^β with β < 0. The record shows such a rise in run a: bin means 104.2, 104.5, 111.0, 116.3, 118.9, 119.4 cps from 16.5 to 21.5 h (lines 63–68), with residuals of L1 going from −10.9 to +4.8. Whether the reading falls over those hours is not in the record. The spec gives only that the readings of run a lie between 67 and 103 before the drop and reach 30 somewhere in the run (Sections 2.2 and A), which places the low readings after the drop (C168, C169).

*Identifiable?* Weakly, and in run a only. τ_ρ rests on the post-drop bins: nine in run a, five in run b and three in run c, counting bins from 14.5 h (band table). The variation to be explained in run a is about 15 cps on a level of 104 to 119 cps, against a weight of 0.05·C, about 5 to 6 cps per bin (our arithmetic). The same bins are where the floor matters most: F̂ is 65 to 75 % of the level there, its band is ±42 cps (item 13), and 1 − c_μ and the tail of A_r·ℓ(t) trade against it. If ρ_r is read from the probe instead (ρ_r ∝ d_r after the drop), τ_ρ is not needed, at the price of p*_r.

*A synthetic study would have to show:* recovery of τ_ρ at the recorded tail amplitude with F drawn across its band; the rate at which a truth with τ_ρ → 0 and a mis-set floor is fitted with a finite τ_ρ; and that τ_ρ fitted on run a transfers to runs b and c at all, given five and three post-drop bins.

*Separating prediction.* The negative exponent comes from the post-drop bins. Fitted on the bins before the drop alone, β̂ is zero within its error; fitted on the bins after it, it is negative. Candidates (a-i) and (g) predict the same sign in both windows. In new data: a respiratory-deficient strain, or a respiratory inhibitor given after the shift, removes the post-shift emission and leaves the pre-shift emission as it was.

### 3.3 (c) Optics: the culture hides its own emission

```
G_r → G_r · T(u_r) ,     T(u) = [ 1 − exp(−α·u) ] / (α·u)                       (2c)
```

T is the fraction of light from a uniformly emitting layer of optical depth α·u that leaves through the face towards the detector, relative to a clear layer, in a one-dimensional approximation (attenuation along the line of sight only; the form is speculative). The detected signal u·T(u) saturates at 1/α.

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| α | optical depth of the culture at u = 1 along the effective path to the detector, at the wavelengths detected | – | speculative for the bioreactor: no optical measurement, path or geometry is given (C69, C73). That dense yeast suspensions scatter and that the relation of turbidity to cell number bends above low density: supported (C89, C90). | not identifiable (below) |

*Identifiable?* No. Expanding, u·T(u) = u·(1 − α·u/2 + …): the first correction is the N² term that the spec already lists as "degenerate with the shape of the latent growth curve" (Section 7). Because u is latent, any smooth saturating distortion of u is absorbed by κ and μ₀. Only a measured N(t) breaks this.

*Does it explain the oxygen behaviour?* Not the sign (inference, conditional on the authors' description of the mean curve, C71). Attenuation lowers the data below the L1 curve where u is largest, in the hours before the drop, when the reading is falling. A model without T would take that up with o^β, β > 0. The record has β̂ < 0 in every ladder. (c) may still be present, and items 8 and 9 of Section 1.1 are what it would look like, but it is not the origin of the negative exponent.

*A synthetic study would have to show* the non-identifiability, so that the term is kept off the ladder for a stated reason: a truth with α up to about 2 is refitted by Eq. 2 with a change of χ² below 9.

*Separating prediction.* With two spectral bands, the ratio of short to long wavelengths falls continuously as the culture thickens and shows no step at the shift. Diluting the culture with its own cell-free medium raises the counts per cell. No other candidate predicts either.

### 3.4 (d) Probe artefacts

```
o_r(t) → [ p_r(t) − z_r ] / [ p_r,ref − z_r ] · (1 + D_r·t)^(−1)                (2d)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| z_r | zero offset of the probe in run r | a.u. | unsupported: neither type nor calibration is stated (C70) | not identifiable (below) |
| D_r | fractional drift of the gain per hour | h⁻¹ | unsupported for this probe; that such sensors drift is established, with no magnitude given (C82) | not identifiable |
| τ_pr | response time of the probe, part of τ_O | s | tens of seconds for two other probes (C81, supported); unsupported for this probe | negligible against 1 h bins |

*Identifiable?* No. To first order an offset rescales the exponent, β → β·(p − z_r)/p, and leaves its sign: ln[(p − z)/(p_ref − z)] rises with p for every z below the smallest reading. The sign could change only if emission depended non-monotonically on the reading. A gain drift multiplies the model by (1 + D_r·t)^(−β), a slow trend that the fit cannot tell from a trend in the cells. A response time of seconds to a minute cannot act on 1 h bins.

*Does it explain the oxygen behaviour?* An offset or a gain error cannot make a negative exponent out of a positive one. They can change its size, most in run b, whose readings are lowest (13 to 57 a.u., spec Section A; C168). A drift can create an exponent of either sign from nothing, and then (d) reduces to (f).

*A synthetic study would have to show* the change of β̂ and of the L2 verdict over a stated bracket of z_r and D_r, with the probe curves held fixed.

*Separating prediction.* In a run of medium without cells, with the probe logged, the reading shows a slow course of the same size as in a run with cells; and a two-point calibration (nitrogen and air) made before and after a run finds a zero or a gain that has moved. Under (a) the reading of medium alone is flat once the medium is equilibrated, and the calibration holds. The dataset's medium file (S2) has photon counts and no probe file (spec Section 1.1; C168), so the behaviour of the reading at zero cells, which Section 3.1 needs, is not in it.

### 3.5 (e) The emitter mix changes at the shift

No change to Eqs. 1–3. In the spec's own decomposition (Section 5.3), G_r = Σ_j ∫ η(λ)·I_j(λ) dλ. Splitting by metabolic mode,

```
G_r·c_μ = η̄_f · Y_f,r ,     G_r·(1 − c_μ) = η̄_x · Y_x,r                         (17)
```

| Symbol | Meaning | Units | Label |
|---|---|---|---|
| Y_f,r, Y_x,r | photons emitted per second at u = 1 by growing and by arrested cells, all wavelengths | s⁻¹ | speculative |
| η̄_f, η̄_x | detection probability averaged over each emission spectrum, including collection | counts per photon | speculative; spectra of yeast emission by growth phase are known from abstracts only (C94–C97) |

*Identifiable?* No: "One broadband channel" (spec Section 7). (e) changes the meaning of c_μ and no prediction of the model. A low post-shift level can be a low yield or a spectrum that has moved out of the 300–650 nm window, and the files cannot say which.

*Does it explain the oxygen behaviour?* Not as stated. It touches oxygen only if the mix depends on the oxygen level, which is candidate (g).

*A synthetic study would have to show* nothing that the algebra does not: the two factors of Eq. 17 enter every prediction as their product. One check is enough, that a truth with η̄_f ≠ η̄_x is refitted by Eq. 2 with no change of χ², so that the term stays off the ladder for a stated reason.

*Separating prediction.* With two bands, the band ratio changes stepwise at the shift and is flat elsewhere. (c) predicts a gradual change with density and (g) a change with every change of the oxygen level.

### 3.6 (f) No oxygen effect: the exponent absorbs a misfit

Eq. 2 with β ≡ 0. The change, if any, belongs in Eq. 3 or Eq. 6, and has to be chosen before the data are fitted again.

*The structural argument.* Near the L1 fit a small β changes the model of bin i by β·σ_i·ln o_i. Write σ_i·ln o_i = P_i + σ_i·ξ_i, where P is the part that the other parameters can reproduce through their own derivatives (a change of μ₀, κ, c_μ, t_½,r, A_r or G_r), in the weighted sense of the fit, and σ·ξ is the rest. With r_i the residual of bin i at the L1 fit and w_i = 1/var_i its weight,

```
β̂ ≈ Σ_i w_i·r_i·σ_i·ξ_i / Σ_i w_i·(σ_i·ξ_i)²                                  (18)
```

Only ξ identifies β. If the residuals were noise, β̂ would scatter about zero with a variance of 1/Σ w·(σξ)², which is what Section 1.3 found when the probe's independent variation was varied. But the residuals of L1 are not noise (Section 1.2, point 2). β̂ is then the regression of a **systematic** residual on ξ. Its sign is fixed by the shapes of the two, it repeats between runs to the extent that both shapes repeat, and it moves with F because F reshapes the residuals where the signal is low. All of this matches items 1 to 4 and 14 of Section 1.1 without any action of oxygen on emission. It does not show that there is none.

*Which misfit?* The record suggests three, none of them tested: the runs differ in how they approach the drop (item 8), the transient amplitude is unstable in run a and exceeds the band in run c (items 6, 15), and the post-drop level is not flat (Section 3.2). The smallest changes that express them are a sharpness per run (κ → κ_r), a transient shape per run (T_e → T_e,r), and Eq. 16. Each removes a parameter from the set that is frozen on the calibration run, and with it part of what the held-out score tests. That cost is the reason not to add them freely.

*Identifiable?* The question for (f) is not whether a parameter is identifiable but whether β is distinguishable from zero. On the structure above it is not, as long as the model that produces the residuals is wrong in a way that correlates with ξ.

*A synthetic study would have to show:* the distribution of β̂ when the truth has β = 0 and one of the three misfits above at its recorded size, with probe curves of realistic collinearity. If the recorded pattern (three negative exponents, L2 earning in both secondary ladders and not in the primary) is common there, (f) is sufficient.

*Separating prediction, available in the existing files and not yet computed.* A placebo regressor does as well as the probe. If o_r(t) of run r is replaced by the probe curve of another run aligned at t_d, or by a smooth curve with the same low-order shape, and L2 is refitted, the fall of χ² and the exponent are of the same size as with the run's own probe. If the run's own probe does clearly better, the information is in the run-specific part of the reading, and (f) is in difficulty. The converse does not hold: under (a) and (b) the slow course of the reading is caused by a latent state that the runs share, so another run's reading can serve nearly as well (Section 3.9). The test is cheap and needs no new data. It can remove (f). It cannot establish it.

### 3.7 (g) Oxygen quenches the visible emitter (added candidate)

The scheme of spec Section 2.1 stops at the formation of the emitter and gives 0 ≤ β ≤ 2. It leaves out a step that review C01 lists: an excited triplet carbonyl can hand its energy to O₂, which removes a photon from the 350–550 nm band. With a triplet that decays at rate k_d without oxygen and is quenched at rate k_q·O, the emitted fraction is 1/(1 + O/K_q) with K_q = k_d/k_q:

```
o_r^β → o_r^(β_f) / [ 1 + f_q·(o_r − 1) ] ,     f_q = (O_ref/K_q) / (1 + O_ref/K_q)          (2g)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| β_f | the spec's β: sensitivity of the **formation** of the emitter to oxygen | – | speculative; range 0–2 (spec Section 2.1) | fitted |
| k_q | rate constant of quenching of the triplet emitter by O₂ | L mol⁻¹ s⁻¹ | unsupported as a number: not found in an open copy in 90 screened records (C118) | – |
| k_d | decay rate of the triplet emitter without oxygen | s⁻¹ | established for two aromatic ketone triplets in water, 1/(10.93 µs) and 1/(15.54 µs) (C100); for triplet acetone not found; in cells unsupported | – |
| K_q | oxygen concentration that halves the emitted fraction | mol L⁻¹ | speculative in cells | k_d/k_q |
| f_q | fraction of triplets quenched by oxygen at the reference level | – | 0.85 and 0.86 for two free aromatic ketone triplets in air-saturated water (our arithmetic on C100); in cells smaller by an unknown factor: speculative | fitted; 0 ≤ f_q < 1 |

The local exponent is β_f − f_q, between −1 and 2. The smallest change to the registered model is therefore none at all in the equation: only the admissible range of β changes, from [0, 2] to [−1, 2].

**This candidate is post hoc.** It was written down after β̂ = −0.46 had been seen, and every recorded exponent (−0.10 to −0.89) lies inside the range it would have allowed. That is not support. The registered range was [0, 2], T9 (iv) failed, and a range widened afterwards cannot be tested on the exponent that prompted it.

*Identifiable?* Only β_f − f_q, at first order, and by Eq. 14 that difference is not separable from (a-i) either. The two parts separate only where the curvature of 1/(1 + f_q(o − 1)) shows, which needs excursions of o far larger than the pre-drop 0.4 in ln o of run a (spec Section 2.2), or an oxygen manipulation that reaches low levels, where formation limits, and high levels, where quenching does.

*A bound it cannot escape (derived here).* With f_q < 1 and no growth coupling, a fractional rise Ω⁺ of the reading across the drop allows a fall of net emission of at most D ≤ Ω⁺/(1 + Ω⁺). The record has D = 0.87 and 0.84 (item 10) and the authors describe the rise of pO₂ at the drop as slight (C109, C28). So (g) cannot be the cause of the drop, exactly as the spec's T3 argues for a positive exponent. It can only modulate a signal whose drop has another cause. Ω⁺ is not in the record: T3 computes the largest fall, not the largest rise.

*A synthetic study would have to show* nothing beyond what (a-i) needs: the two are one model at the order the data reach.

*Separating prediction.* Raising the oxygen fraction of the inlet gas at fixed cell state lowers the 350–550 nm emission within a few τ_O, by about f_q·Δln O, and lowering it moderately raises the emission; at low enough oxygen the sign reverses, because formation fails. (a) predicts no change, and the spec's original scheme predicts the opposite sign. With two bands, the long-wavelength band does not fall with the short one.

### 3.8 The candidates side by side

The first four columns are predictions for quantities that could be computed from the existing files under a specification written in advance (Section 6); none of them is in the record. The last three need new data.

| Candidate | Label for this culture | β̂ before the drop / after it | Own probe against placebo | Reading turns up at the drop | Supply step at fixed cell state | Band ratio | Dilution with cell-free medium |
|---|---|---|---|---|---|---|---|
| (a) reading as an effect of uptake; emission following uptake | supported for the reading; speculative for the emission | negative / negative | own probe better only in what is specific to the run (Section 3.9) | yes, after t_d by about τ_O | no change of emission | flat | counts per cell unchanged |
| (b) respiratory source after the shift | speculative | zero / negative | own probe better after the drop, and only in what is specific to the run | yes | no prompt change | step at the shift if the emitters differ | unchanged |
| (c) optics | speculative | positive or zero / zero | no difference | not predicted | no change | gradual, with density | counts per cell rise |
| (d) probe offset, gain, drift | unsupported | same sign as the truth, size changed | no difference if drift alone | not predicted | – | – | – |
| (e) emitter mix at the shift | speculative | zero / zero | no difference | not predicted | no change | step at the shift | unchanged |
| (f) misfit only, no oxygen effect | supported (the null) | any sign, not stable between windows | no difference | not predicted | no change | flat | unchanged |
| (g) oxygen quenches the emitter | speculative | negative / negative | own probe better | not predicted by (g); needs (a-ii) | emission falls when oxygen is raised | short band falls, long band does not | unchanged |

The labels are for the mechanism as the cause of the recorded oxygen behaviour in this culture. The labels of the individual steps, some of which are established in other systems, are in Section 2.

### 3.9 What each candidate says about the slow part of the reading

Section 1.4 suggests that the information on the exponent lies in the slow course of the reading and not in its hour-to-hour fluctuation. Each candidate therefore has to say what that slow course is.

| Candidate | Slow course of the reading that it predicts | What would count against it |
|---|---|---|
| (a) reading as an effect of uptake | The reading is the saturation value times (1 − deficit), with the deficit proportional to uptake (Eq. 13). It falls as the culture thickens, fastest just before the drop; steps up within minutes when uptake by fermenting cells stops; then falls over hours if respiration is induced. Aligned at t_d, the three runs have one shape up to a scale factor. Nothing slow happens that the cells do not cause. | A slow change of the same size in a vessel with medium only. Turning points that do not follow t_d. The first ten hours, already: the authors report a fall and a rise there that they do not attribute to the cells (C71). |
| (b) respiratory source after the shift | Says nothing about the reading by itself. With Eq. 15, the fall of the reading after the drop has the time constant τ_ρ of the rise of post-drop emission. | A flat reading after the drop while the photon tail rises, or the reverse. |
| (c) optics | None. Optics does not touch the probe. The slow course is whatever (a) or (d) makes it, and the exponent can pick up attenuation only because both change with density. | – |
| (d) probe artefacts | A zero offset leaves the shape and stretches ln o where the reading is low. A gain drift is a change over the whole run, of either sign, with no feature at t_d, the same with medium only, and unrelated between runs. Fouling grows with density and does not reverse at the drop. | A slow course whose features are tied to t_d in all three runs. |
| (e) emitter mix | None. | – |
| (f) no oxygen effect | None for the reading. It needs only that the slow course correlates with the structured residual of the growth model, which any curve with a feature near the drop does. A different curve of the same slow shape should then give the same exponent. | An exponent that survives only with the run's own reading. |
| (g) quenching by oxygen | Takes the reading as given and as the cause. It requires the emission to follow **every** slow movement of the reading with one elasticity, including the fall and rise of the first ten hours. | An exponent of zero in a window where the reading moves for reasons other than the cells. |

Two consequences for the tests of Section 6.2.

- Under (a) and (b) the slow course is caused by the latent state, which is much the same in the three runs. The reading of another run, aligned at t_d, is then nearly as good a regressor as the run's own. So a placebo test of that kind does not separate (a) and (b) from (f). It separates only the run-specific part, which Section 1.4 suggests is small.
- The first ten hours are a natural experiment of a kind. If the reading moves there for reasons that are not uptake by the cells, as the authors suppose (C71), then (a) and (b) predict no relation between that movement and the emission, and (g), or any direct action of the level, predicts the same exponent as later (P-G of Section 6.2). The emission is low there and the transient and the floor are large, so the power may be poor, and a synthetic study has to say so before it is tried.

## 4. What measurement would decide

### 4.1 Measurements, in order of what they would settle

| # | Measurement | What it fixes | What it separates |
|---|---|---|---|
| 1 | **Oxygen manipulation at fixed cell state.** Steps of the oxygen fraction of the inlet gas (nitrogen, air and oxygen blended), or of the stirring speed, up and down, at several levels, once in the growth phase and once after the shift; photons and probe logged throughout. | Whether the oxygen level acts on emission at all, with what sign and size; k_La and τ_O from the response of the reading. | (g) against (a) against the spec's positive exponent, which Eq. 14 shows the existing files cannot do; all three against (f). The steps take minutes and are reversible, so each culture is its own control. |
| 2 | **A probe calibration record, and one medium-only run with the probe logged.** Two-point calibration before and after each run. | z_r, p*_r, the drift D_r; the behaviour of the reading with no cells, including the first hours that the authors call enigmatic (C71). | (d) from everything else; it also supplies what (a-i) and (a-ii) need and cannot fit. |
| 3 | **Uptake measured, not inferred:** oxygen and carbon dioxide in the off-gas, or the dynamic method (gas off, gas on). | Q(t) in absolute units; the respiratory quotient, which marks the shift independently of the photons; χ and ρ_r. | (a) and (b) from each other: whether emission after the shift follows respiration. |
| 4 | **Cell density alongside the photons:** an in-line turbidity probe, or samples counted at stated times. | u_r(t), which is latent in every fit so far (C67). | (c) from the growth law; the three readings of T5 (item 8 of Section 1.1); the misfits of (f). |
| 5 | **A dark file and a water file in the vessel.** Detector closed; then the vessel with water at 30 °C. | The split of F into dark rate and steady medium emission. | Removes the entanglement of β, c_μ and A with the floor (items 13, 14). |
| 6 | **Two spectral bands**, by a filter moved in and out on a fixed schedule. | The band ratio against time. | (e): a step at the shift. (c): a drift with density. (g): a change with the oxygen level, in measurement 1. |
| 7 | **An antioxidant dose series** of four or more doses at one culture state, probes logged. | The dose law of the quench, which two doses cannot give (spec Section 6.2, note on antioxidant dose scaling); whether the quench changes uptake. | Whether the source of the growth-phase emission is reached from the medium within a minute. It does not separate the oxygen candidates. |
| 8 | **A respiratory-deficient strain, or a respiratory inhibitor after the shift.** | The origin of the post-shift emission. | (b). This touches Section 8 of the spec and is listed for completeness. |
| 9 | **Dilution with cell-free medium** in the vessel. | Counts per cell against density at fixed medium. | (c). |

Measurement 1 is the one that decides the question this note was asked. Measurements 2 and 5 cost one run each and no cells. Without 1, no analysis of the existing files can say whether oxygen acts on emission; the most they can say is whether the probe curve of a run carries information that a placebo does not (P-A, Section 6.2).

### 4.2 Existing open datasets

The search covered Zenodo, DataCite, Figshare, Dryad, Mendeley Data, OSF and SHARE, and the data statements of full texts in Europe PMC (search log V3-ds). Only repository records and file listings were read. No data file was downloaded or opened, so what a deposit contains is known from its description and its file names only.

| Dataset | DOI | Licence | System | Photon time series | Which of the deciding measurements it has |
|---|---|---|---|---|---|
| [Vahalova2020data], the dataset of the record | 10.5281/zenodo.4382342 | CC BY 4.0 | *S. cerevisiae*, bioreactor, Fenton, ascorbate | yes | an uncalibrated oxygen reading, pH, temperature; ascorbate at two doses; a medium file. No oxygen manipulation, no uptake, no density in the photon runs, no dark file, no filters (C28, C67, C73, C170, C173). |
| [Oros2018data] | 10.5281/zenodo.1135265 | CC BY 4.0 | wounded leaves of *Spathiphyllum*, in vivo | yes, by file name | oxygen manipulation of the all-or-none kind (three leaves under nitrogen, three in air); filter-wheel and temperature files. No dissolved oxygen or uptake (C132). |
| [Mould2026data] | 10.17632/p9strsym2t.1 | CC BY 4.0 | mammalian cell lines | yes, by file name | by file name only: an empty-chamber file, medium controls, cell counts; a drug treatment (C38). No oxygen series (C133, speculative). |
| [Gallep2025data] | 10.25824/redu/ua0uke | CC BY-NC 4.0 | algae | delayed luminescence after excitation, not spontaneous emission | a dose series of a toxicant (AgNO₃, six levels in triplicate). Nothing on oxygen. Non-commercial licence: not to be redistributed here (C134). |
| [Tessaro2018data] | 10.5061/dryad.nf1r0f6 | CC0 1.0 | *E. coli* and *Serratia marcescens* cultures | not determined from the record (one SPSS file) | hydrogen peroxide injections. Nothing on oxygen, density or dark counts. The interpretation in its title is not used here (C135). |

**Not found in 1,995 screened records** (C136; the sum over the queries of search log V3-ds, not de-duplicated except for Figshare and Dryad): an open dataset that pairs a photon time series with a measured dissolved-oxygen, oxygen-uptake or respiration series. In the same records: none with an antioxidant dose series; no other microbial batch culture with an oxygen manipulation; no deposit with a dark-count file stated as such.

**Known and not open.** [Bereta2021], from the laboratory of the dataset, reports one simultaneous measurement of dissolved oxygen and emission in a growing yeast culture (its Fig. S2), with the data available on request only (C79). It is the one record found that would bear directly on candidate (a). No one has been contacted.

**What follows.** No existing open dataset can decide the oxygen question. [Oros2018data] could test, in another organism, the single prediction on which the candidates do not differ, that emission falls without oxygen. The measurements of Section 4.1 would have to be made.

## 5. Can the twelve Fenton files calibrate counts per oxidant event?

No. They can give one setup-specific ratio at one dose, and three scaling facts that the record already holds.

**What Methods give** (C74, C75). Cells in 3 mL of Milli-Q water in a 35 mm Petri dish, at 0, 10⁷, 10⁸ or 10⁹ cells mL⁻¹; 50 µL of FeSO₄ to a final 0.5 mM; then 50 µL of H₂O₂ to a final 2.5 mM, injected "after approximately 1 min" by Methods and "after 10 seconds of background measurement" by Results; about 10 min of recording; three files per cell concentration. The twelve files are all at this one pair of doses. The paper's dose series (Fig. 3c: 50 nM to 0.5 mM FeSO₄ against 25 µM to 25 mM H₂O₂ at 10⁸ cells mL⁻¹) is in the deposit as a single summary table of 60 s sums, `Fig3/Fig3c_Fenton-yeast.xls`, with no kinetics and no role in the spec ([data/README.md](../data/README.md); C170). Not stated: the stock concentrations, whether the 3 mL includes the two additions, the geometry of the dish chamber, and whether the detector unit is the one used on the bioreactor (C73, C74).

**What could be derived.**

- *The amounts dosed* (our arithmetic, assuming a final volume of 3.10 mL, which the text does not state): 1.55 µmol of Fe²⁺, 9.3·10¹⁷ ions, and 7.75 µmol of H₂O₂. Fe²⁺ is the minority reagent, five to one. By the reaction the paper writes, Fe²⁺ + H₂O₂ → Fe³⁺ + HO• + OH⁻, the first pass forms at most one HO• per Fe²⁺.
- *A ratio of counts to reagent, in the dish.* From the record (line 16), the 60 s sums are 33,762 counts without cells and 119,336 with 10⁸ cells mL⁻¹. Set against 9.3·10¹⁷ Fe²⁺ ions this is of order 10⁻¹³ counts per ion dosed, with or without the subtraction of the cell-free sum (our arithmetic on numbers of the record; an order of magnitude, not a registered statistic and not a calibration).
- *Three scaling facts, already in the record.* The response is sub-linear in cell number between 10⁷ and 10⁸ cells mL⁻¹ (q = 0.60, item 9 of Section 1.1) and falls at 10⁹ by the paper's account (C76). The decay is neither exponential nor, in ten of twelve files, an acceptable power law (item 12). The level before injection is not a stable background: in file d the late level lies 212 cps below it (item 11).

**What could not be derived, and why each gap is fatal to a calibration.**

1. *The number of oxidant events.* The paper measured neither the consumption of H₂O₂ nor the oxidation of Fe²⁺. One HO• per Fe²⁺ is what the paper's equation gives for the first pass. Whether iron is cycled back, and how much HO• is lost to reactions that make no light, is chemistry that the paper does not give and that was not read for this note; [Ivanova2012] publish a kinetic scheme of the reaction (C20).
2. *The share of events that meet a cell.* The cell-free files emit a quarter to a third of what the 10⁸ files emit (our arithmetic from line 16), so Fenton chemistry in water makes light without biomass (C07, C75). The cell-associated part is a difference of two sums whose additivity is assumed.
3. *The kind of event.* The files hold extracellular HO• attacking washed cells in water for a minute. The bioreactor runs hold endogenous oxidants in growing cells in YPD for hours. Nothing links the photon yield per event of one to the other. The paper's own account of the 10⁹ files invokes access of the reagents to the cells (C76), which has no counterpart in a growing culture.
4. *The geometry and the medium.* A 3 mL layer about 3 mm deep (our arithmetic: 3 cm³ over the area of a 35 mm dish) in water, against 750 mL of YPD in a vessel whose optical path to the detector is not given (C69). The spec already rules that "No amplitude is compared across vessels" (Section 5.2).
5. *The time window.* A 60 s sum takes an unknown share of a decay that is still running at 400 s (item 12).
6. *The dose axis.* A calibration needs counts against events over a range of events. The twelve files hold one point. The summary table of Fig. 3c could give the slope of the 60 s sum against dose at 10⁸ cells mL⁻¹; it would still be a slope against reagent dosed, in the dish.

**What would make a calibration possible** (new measurements): the Fenton doses given in the bioreactor geometry, in the medium of the runs; the H₂O₂ consumed or the Fe²⁺ oxidised measured alongside the counts; and a light source of known photon rate in place of the culture, which gives the collection efficiency that every absolute statement needs. Until then the model's G_r stays what the spec says it is, a lump of yield, spectral overlap, collection efficiency and N_max (Section 2.3), and no count rate in this repository can be turned into a rate of oxidant events.

## 6. How a second model could be tested honestly

### 6.1 What has been seen

A second model is written by people who know the following, and the list is part of any specification that follows.

- Every number of both run records: the mean of every 1 h bin of runs a, b and c with the L1 curve beside it (lines 48–103), every fitted parameter of three ladders, every test statistic, at F̂ and across the band of F.
- Everything in Section A of the spec, including the published Fig. 4 with its three-run mean curves of emission, pH and pO₂.
- The authors' description of the pO₂ curve (C71) and every passage quoted in this note.
- The post hoc synthetic check (Section 1.3).
- The post hoc probe statistics (Section 1.4): per run, the hour-scale fluctuation of the reading, the collinearity statistic and the linearised scatter of the exponent, with their placements among the synthetic arms. The authors of this note have read that report, and anyone who writes the next specification will have.
- This note. Its candidates, and candidate (g) in particular, were written after the exponent had been seen.

Not seen by any person or agent, as far as the spec and the records show: the probe curves themselves, beyond their ranges, their values at the drop, three raw correlations with the counts, Ω_b and Ω_c, the two pH kink times and three collinearity figures (spec Sections A, 4.2; lines 13–14); and the photon files at a resolution finer than 1 h, beyond the peaks, the drop times, the T5 slopes and the ascorbate statistics. The code has read all of these files, and on 2026-12-04 a program read the three probe files once more for the statistics of Section 1.4; by that report no value of the series was looked at. The record's statement that its search "cannot be shown to be exhaustive" (record README, part E; C172) concerns readings of the specification taken by the code, not looks at the data.

### 6.2 What in the dataset could still be a prediction stated in advance

None of the following validates a new model. Each is a separating prediction of Section 3 about a quantity that has not been computed. The tag is the spec's (Section 6.1): blind, figure-level, or seen.

| ID | Quantity | What each candidate predicts | Blindness |
|---|---|---|---|
| P-A | L2 refitted with a placebo regressor in place of the run's own probe: the probe curve of another run aligned at t_d, and a smooth low-order curve | (f), (c), (d-drift), (e): fall of χ² and exponent as with the own probe. (a), (b): nearly the same, as far as the slow course is shared between runs (Section 3.9). (g): the own probe does better where the runs differ. A clear advantage of the own probe counts against (f); no advantage decides nothing. | blind: no placebo fit has been made |
| P-B | β̂ fitted on the bins before the drop alone and on the bins after it alone, shapes otherwise frozen | (b): zero before, negative after. (a-i), (g): negative in both, equal within error. (f): no constraint; a change of sign counts for (f). | the whole-run value is seen; the split is blind |
| P-C | Time at which the reading turns upward, against t_d, per run | (a-ii), (b): within 0.25 h + τ_O after t_d, never before. (f): no fixed order. | figure-level for the mean curve (C71; spec Section A: "a small bump at the drop"); blind per run |
| P-D | Ω⁺_r, the largest fractional rise of the reading from t_d − 0.25 h to t_d + 0.5 h, against D_r | (g) without growth coupling needs D_r ≤ Ω⁺_r/(1 + Ω⁺_r); with D_r = 0.87 and 0.84 this is expected to fail by a wide margin, which would rule out (g) as the cause of the drop | D_r seen; Ω⁺_r figure-level ("slightly increased") |
| P-E | The reading over the hours after the drop, predicted from the photon tail of the same run through Eqs. 2b, 15, 16 | (b): the reading falls as the tail rises, with one τ_ρ for both. (f), (e): no relation. | run a: seen in part (the reading reaches 30 after the drop, spec Sections 2.2 and A; the tail is in the record). Runs b, c: blind for the reading, seen for the tail. |
| P-F | Rise of the reading at the shift as a multiple of the deficit just before it, per run | (a-ii): the same multiple in the three runs. | blind; needs a rule for p*_r |
| P-G | β̂ fitted on the first ten hours alone, where the reading falls and rises for reasons the authors do not attribute to the cells (C71) | (g), or any direct action of the level: the same exponent as later. (a), (b): zero. (f): no constraint. | the mean pO₂ curve is seen at figure level; the early residuals of runs a to c are seen (item 6); the split fit is blind |

Limits of this list. There are three runs, so no prediction can carry a significance level, as in the spec (Section 4.3). P-A and P-B refit a model whose main outputs are seen, and their thresholds can only come from a synthetic study. P-C to P-F need the probe files to be read in a new way. The blind tags hold only if no summary of those files is looked at before the thresholds are fixed. One such look has been made (Section 1.4). Its three statistics do not give the timing, the size of the step at the drop or the course after it, so the tags of P-C to P-F stand, with that exposure declared. P-G is weak by construction: the emission is low in the first ten hours and the transient and the floor are large there.

**Not usable as held-out data any more:** the 1 h bins of any run, for any model of the shape of the growth phase or of the drop; the split into a calibration run and two held-out runs, since all three rotations have been scored and read; every statistic of T1 to T13; the Fenton sums.

### 6.3 What must wait for new data

- The sign and size of any direct action of the oxygen level on emission, and with it the separation of (a) from (g) (Eq. 14).
- Any confirmatory test of a new description of the growth-phase shape, of the approach to the drop, or of the post-drop tail. These were fitted to bins that are now seen, by a model family chosen after seeing its residuals.
- The optical term, the emitter mix, the split of the floor, and every absolute yield (Sections 3.3, 3.5, 5).
- A honest held-out score. It needs runs that no fit has touched.

### 6.4 Staging

1. **This note**, and the owner's answers to the questions of Section 7.4.
2. **A second specification**, as a new document. docs/model-spec.md stays as it is and its verdicts stand; T9 (iv) failed and is not scored again. The new document opens with an exposure section built from Section 6.1, gives the equations, the fit domain and the noise model of the probe, and separates two classes of test: *exclusion tests* (P-A to P-G, on the existing files; they can remove a candidate and cannot confirm a model) and *confirmatory* (on data not yet obtained). It is committed before any code reads the probe files in a new way.
3. **A synthetic study with its predictions written first**, as the plan of the post hoc check did. The generator must do three things the repository's does not. It must produce a structured misfit of the recorded kinds (Section 3.6). It must make the reading from the latent state through Eq. 15, with a slow course of the kind Section 3.9 describes, and not as a dip that returns to 1 times an hourly factor. And its probe must be accepted or rejected, before any fit, by the three statistics of Section 1.4: a synthetic probe is admissible only if its Ŵ, K and σ_lin fall near the measured values in all three runs at once, which the present generator fails. The study then needs at least three arms for the slow course: caused by uptake (a), a drift unrelated to the cells (d), and a mixture, each with the exponent's true value at 0 and away from it. Every threshold of P-A to P-G is set from it. An exclusion test whose false-positive or false-negative rate in that study is above a limit fixed in the specification is demoted to "reported, decides nothing".
4. **Code and a recovery check** on synthetic series; on the real files the structural check only.
5. **One run of the exclusion tests** on the existing files, recorded and published as the two runs were. A candidate whose separating prediction fails is dropped. No fitted value from this stage is reported as a finding.
6. **Confirmatory predictions for new data**, with numerical ranges, frozen before any new file is obtained or opened. Section 4 lists what the new data would have to contain.

Stages 2 to 5 use no new data and can end with the statement that the oxygen exponent of the registered model is not interpretable in these files. That would be a result worth having.

## 7. Recommendation

### 7.1 The preferred design: one latent state, two outputs

Treat the oxygen reading as something the model must **predict**, not as an input that multiplies the emission. The design is Eqs. 1 and 3 of the spec unchanged, Eq. 2b in place of Eq. 2, and Eqs. 15 and 16 added:

```
C_r(t) = F + A_r·ℓ(t) + σ_r(t)                                                 (1)
σ_r(t) = G_r · u_r · [ c_μ·φ_r + (1 − c_μ)·ρ_r ]                               (2b)
du_r/dt = μ₀·u_r·φ_r ,   φ_r = (1 + κ)(1 − u_r)/(1 + κ − u_r)                   (3)
τ_ρ · dρ_r/dt = (1 − φ_r) − ρ_r                                                (16)
τ_O · dp_r/dt = p*_r·[ 1 − Γ_r·u_r·(φ_r + χ·ρ_r) ] − p_r                       (15)
```

with the reading scored only over a late window fixed in advance (a few hours before the drop to the end of the file), because Eq. 15 is known at figure level not to describe the first ten hours (Section 3.1).

| Rung | Added | New parameters | What it tests |
|---|---|---|---|
| V0 | – (the registered L1, refitted unchanged) | – | baseline; its outputs are seen |
| V1 | the reading as a second output, with τ_ρ → 0 | shared: χ, τ_O; per run: Γ_r, p*_r | whether one growth curve, with one arrest time per run, accounts for the photons and for the reading around the shift |
| V2 | a finite τ_ρ | shared: τ_ρ | whether the post-drop emission and the post-drop fall of the reading follow one respiratory variable (candidate b) |
| V3 | a direct factor o_r^β on σ_r, with −1 ≤ β ≤ 2 | shared: β | whether anything is left for the level to explain once uptake is accounted for (candidates g and the spec's original β) |

Not on the ladder, each for a stated reason: the optical term α (not identifiable without N(t), Section 3.3); the probe zero and drift (not identifiable, Section 3.4); the emitter mix (one channel, Section 3.5); per-run shapes (they empty the held-out score, Section 3.6).

Before any rung is fitted, the exclusion tests P-A to P-D and P-G of Section 6.2 are run on the registered model. If a placebo regressor does as well as the run's own probe, the exponent carries nothing that is specific to a run, V3 is dropped, and the specification states that the exponent of the registered model cannot be told from any slow course that the runs share. V1 and V2 stand either way, because they use the reading as an output, and because they test (a) and (b) where Section 1.4 suggests the information is: in the slow course of the reading, which they have to predict.

Every symbol of this design is labelled in Sections 3.0 to 3.2. In short: the oxygen balance is established engineering and its constants are unsupported for this vessel; ρ_r, τ_ρ, χ and Γ_r are speculative as the description of this culture; p*_r is unsupported.

### 7.2 Reasons

1. **It answers the spec's own objection.** "Oxygen is consumed by the cells, so the reading is partly an effect of the state the model is trying to explain" (Section 7). An output equation is the direct way to write an effect.
2. **An exponent on the level cannot be interpreted in these files** (Eq. 14). A negative exponent on the level and a positive coupling to uptake are one equation at the order the data reach. The registered range excluded the half of that equation which the mass balance makes the natural one. An output equation does not have this ambiguity: it can be wrong in a way a residual shows.
3. **It uses measured information that the registered model leaves unused.** The probe has twelve samples per photon bin and, around the shift, a feature that the photons also have. The arrest time and sharpness, which now rest on one or two photon bins per run (spec Section 11), would rest on both.
4. **It states in advance where it will fail.** The first ten hours of the reading, the saturation reading, and the constancy of k_La are named weak points, not discoveries waiting to be explained after a fit.
5. **It adds little.** Two shared and two per-run parameters for V1, one more for V2. No candidate that the files cannot identify is given a parameter.
6. **It leaves the slot that Section 8 of the spec needs** (Section 7.5).

What it costs: a noise model for the probe has to be fixed without looking at the probe, or after a declared look (question 1 below); and because the probe has many more samples than the photons have bins, the relative weight of the two outputs is a choice that the synthetic study must justify.

### 7.3 The alternatives, ranked

1. **The exclusion tests alone, the registered model unchanged.** P-A to P-D and P-G as a short second specification. Cheapest. It can remove (f) or (g) and it cannot separate (a) and (b) from (f) (Section 3.9). It adds no model and is the first stage of the preferred design in any case.
2. **The preferred design** (Section 7.1) without V3. If the exclusion tests favour (f), this is what remains.
3. **A wider range for β, or the deficit form (2a), and nothing else.** No new content: by Eq. 14 it is the registered L2 with another prior. It would turn a failed prediction into an allowed value after the fact. Not recommended.
4. **Per-run shapes** (κ_r, T_e,r). They would lower every χ² of Section 1.1 and remove most of what the held-out runs test. Not recommended without new runs.
5. **Optics or emitter mix as fitted terms.** Not identifiable in one channel without N(t). They wait for measurements 4, 6 and 9 of Section 4.1.

### 7.4 Open questions for the owner

1. **A second declared look at the probe files.** One has been made (Section 1.4). It measured the hour-scale fluctuation and showed that the generator's probe is unlike the real one. What a synthetic study now needs is the slow course of the reading. It can be generated from Eq. 15 and bracketed, or measured by a short list of summaries fixed in advance (for example the reading at a few stated times relative to t_d). The second way would cost the blind tags of P-C to P-F. Which is preferred?
2. **Order of work.** Should the exclusion tests P-A, P-B and P-G be registered and run first, as the cheapest way to learn whether the exponent is specific to a run, to a window, or to neither, before a second specification is written in full?
3. **The saturation reading.** Is p*_r to be fixed by rule (the largest reading of the run) or fitted? Fixed is testable and possibly wrong; fitted is neither.
4. **New data.** Measurement 1 of Section 4.1 decides the oxygen question and nothing in the existing files can. Is a new experiment, or a request to the authors (calibration records, a medium-only probe log, the single simultaneous record of [Bereta2021], C79), within reach? No one has been contacted, and none will be without authorization.
5. **pH as a third output.** The probe files hold pH, and T4 found its kink within 0.25 h of the drop in both held-out runs (line 14; C172). It could anchor the growth curve as the oxygen reading does, with a buffer capacity as its unsupported constant. In or out?
6. **Two pieces of arithmetic in this note** go slightly beyond copying the record: the count of bins where the residual exceeds the band (item 6 of Section 1.1) and the order of magnitude of counts per Fe²⁺ ion (Section 5). Both use printed numbers only. Strike them if they read as new statistics.
7. **Standing of the result.** Whatever a second model does on these files is exploratory. Is that acceptable as the stated standing of the next record?

### 7.5 What this design would later need for proton-motive force and ATP

Section 8 of the spec replaces the arrested-cell share by (1 − c_μ)·[1 + c_p·(p − 1)], with p the relative proton-motive force "from an upstream respiration model, not from this dataset", and says the extension is untestable with the current data (C36, C54). The design above supplies the first two variables of such an upstream model, the respiratory activity ρ_r and the uptake q_r, with the probe as their observable. To carry p and the ATP turnover j it would need three things it does not have. First, uptake in absolute units (measurement 3), so that q_r is an electron flux and not a relative reading. Second, a way to move p at fixed uptake, which is what an uncoupler and an ATP-synthase inhibitor do in opposite directions; this is the scaling test of Section 8, and no open dataset pairs either with photon counts (C54). Third, a post-shift signal large enough to carry the test: under Eq. 2b the term that Section 8 modifies is (1 − c_μ)·ρ_r, which in the record is some tens of cps above a floor that is itself uncertain by ±42 cps (items 13, 14), so the dark file and the water file of measurement 5 come before any of it. In isolated mammalian mitochondria a model gives radical production rising with membrane potential (C66); nothing read for this note measures the corresponding quantity in yeast, or in photons, and the extension stays speculative. A published model of the upstream kind exists for baker's yeast, with parallel respiratory and fermentative pathways governed by a respiratory capacity (C186, abstract only; none of its parameters was read), and later process models build on it (C187). Its central hypothesis is disputed (C181, C183, C184), so it would enter as one more labelled assumption and not as established structure.

## 8. What this note does not claim

- It reports no fit, estimate or result. Every number about the data is copied from the record or the spec, or is marked as our arithmetic on such numbers.
- It does not claim that oxygen acts on the emission of these cultures, with either sign, or that it does not.
- It does not claim that any candidate of Section 2 is the explanation. Each is a hypothesis with a label. The labels for this culture are those of Section 3.8: (f) is supported as the null, and (a) is supported for the reading but speculative for the emission; the others are speculative or unsupported.
- It does not claim that the preferred design is correct or that it will fit. Section 7.2, point 4, names where it is expected to fail.
- Candidate (g) and the range −1 ≤ β ≤ 2 were written after the exponent was seen. They are not supported by it.
- It makes no claim about absolute photon yields, emitter identity or spectra, and none about signalling, coherence or diagnostic use.

## Corrections after review of PR #21 (2026-12-04)

Made after an outside review of the pull request that brought this note into the repository. Nothing else in the note was changed.

- Line 93: the slight rise of pO₂ at the drop is cited to C109 and C28, which state it; C71 does not, and it stays for the rest of the authors' description.
- Line 157: 183 and 180 screened records become 172 and 170. In search log V2-D, rows W5 to W8 appeared twice, and five rows gave more records screened than returned (C113).
- Line 434: the slight rise at the drop is cited to C109 and C28, as on line 93.
- Line 505: 1,996 screened records become 1,995; the Mendeley Data queries returned 24 records, not 25 (C136).
- Line 547: the quotation from part E of the record's README concerns readings of the specification taken by the code, not looks at the data; the sentence now says so.
- Line 651: the labels for this culture were said to be speculative or unsupported throughout, which contradicted Sections 2.0, 2.1, 2.6 and 3.8; the sentence now gives the labels of Section 3.8.
