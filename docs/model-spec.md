# Model specification: effective emission law for yeast autoluminescence

Status: specification written 2026-12-02, before any model on the ladder was fitted to any data. (A1.1) Amendment 1 (Section 12), also dated 2026-12-02, fixes readings that the first text left open and corrects one erratum. It was made before any model was fitted to a file of the dataset and before any statistic of Section 6 was computed. The model core and the file readers now exist (`src/main.rs`, `src/data.rs`). The model has been run on synthetic series only; the readers have been run on the dataset only to print the structural table in Section A. The simulator this document specifies is a hypothesis, not evidence.

How to read this document:

- Citation keys in square brackets resolve in [references/references.bib](../references/references.bib). Claim tags such as (C56) point to rows in [evidence/claim-ledger.csv](../evidence/claim-ledger.csv), which give the passage each claim rests on and how much of the source was read. Tags C01–C55 belong to [review/prior-work.md](../review/prior-work.md).
- Every coefficient and assumption carries one of five labels: established, supported, contested, speculative, unsupported. For a fitted coefficient the label describes the evidence that the term exists and has the stated form; its value is "fitted".
- "Dataset" means doi:10.5281/zenodo.4382342 [Vahalova2020data], CC BY 4.0, the raw data of [Vahalova2021]. File paths are relative to the unpacked archive. The files are not copied into this repository. (A1.2) That DOI is the concept DOI of the record. The files used are those of version doi:10.5281/zenodo.4382343, listed in [data/README.md](../data/README.md) with a SHA-256 value for each file; PR #4 reports it as the only version. The analysis is tied to those checksums, whatever versions the record lists later.
- All times are **file time**: seconds since the first row of a file, divided by 3600. The published Fig. 4 uses a time axis that differs from file time by about 1 h (spec-coder's comparison of the steepest drop: 12.9–13.3 h in the files, about 12 h in the figure). (A1.3) Row k of a photon file, with k = 0 for the first row, is taken to cover file time k s to k + 1 s. A probe file carries its own time column in hours, first row 0.083333 h. That column is used as it stands and is assumed to share its zero with the photon file of the same run (unsupported assumption: nothing in the sources of this document fixes an offset between the two clocks, and none is fitted). An offset would enter test T4 one for one, and would shift o_r(t) and the window of Ω in test T3.
- "cps" means counts per second in the detector's 1 s bins.
- (A1.1) Text added or changed by an amendment carries a tag such as (A1.7), which points to an entry of the amendment log in Section 12. No amendment has changed Section 6.

## A. What was looked at before writing (prior exposure)

Predictions below are only as blind as this section allows. Each prediction in Section 6 carries a blindness tag that refers back to it.

**Coordinator, before this task.** Per bioreactor run: the range of 5-minute mean counts (about 100 to 950, 1250 and 1680 cps in runs a, b, c) and the raw correlation of counts with the third probe column (0.48, 0.74, 0.43), and near-zero correlation with the pH, stirring and temperature columns.

**Spec-theorist (author of this document).**

- The full text of [Vahalova2021], including the published Fig. 4 (rendered from the PDF and viewed). From that figure: the three-run mean rises to about 1270 cps and falls within about 0.7 h to about 250–300 cps, then declines slowly; pH shows a kink and pO₂ a small bump at the drop; in Fig. 4b the 0.1 mM ascorbate trace dips, then exceeds the no-ascorbate trace before dropping, and the 1 mM trace falls to about 220 cps and reaches about 100 cps within roughly half an hour.
- The first 12 and last 3 rows of every Fig. 4 file and of S2; the first 200 rows of S3 (about 45 cps).
- The first roughly 90 values of Fenton kinetics files "a" (no cells) and "g" (10⁸ cells mL⁻¹). The decay after injection in file "a" is visibly not a single exponential: counts fall from 4622 to about 700 in 10 s and to about 440 in 20 s.
- The whole of S4 (cell counts and glucose; both sheets), Fig. 3c and S1 (summary tables), and the header of Fig. 3d.
- No correlation, regression or fit was computed. Two back-of-envelope ratios were formed from numbers received from the spec-coder; they are disclosed where they are used (Sections 3.4 and 6, tests T5 and T10).

**Spec-coder (reviewer), relayed in the collaboration room before this document was written.** Column layout and sampling of every file; pO₂ ranges per run (30–103, 13–57, 34–101, arbitrary units); the byte-identity of Fig. 4b file "a" and Fig. 4a run c; injection gaps in the ascorbate files (zero-count blocks at 12.11–12.16 h and 12.00–12.08 h) with mean counts before and after (1307→382 cps at 0.1 mM, 1522→223 cps at 1 mM), recovery to a 5-min maximum of 1913 cps at 13.4 h (0.1 mM) and none (1 mM); window means of S2 (about 205, 187, 157, 126, 103, 91 cps over 0–300 s, 300–10³ s, 10³–3×10³ s, 3×10³–10⁴ s, 10⁴–3×10⁴ s, 3×10⁴–6.3×10⁴ s); time of the steepest 5-min drop per run (12.92, 13.25, 13.33 h) and pO₂ there (91.8, 39.8, 64.7); peak 5-min means of runs a and b (952 cps at 12.5 h, 1253 cps at 12.0 h); the start level of run c (about 1600 cps); last-hour levels (116, 125, 131 cps for a, b, c; 112 and 94 cps for the ascorbate runs); Fano factors of 1 s counts (medians 1.03–1.12); Fenton injection indices and pre-injection means (63–797 cps). The spec-coder also ran two synthetic-data checks, summarised in Sections 4.3 and 7.

**Spec-coder, during review of the first draft.** The position of the peak bin in all 12 Fenton files (s = 30–82, and 165 in file "l"); the type and length of S3 (tab-separated text, 133,769 bins, 37.2 h); a scan of 60 s means over the whole of S3, which found no step larger than about 17 cps anywhere, the three largest at 3.8, 9.7 and 11.7 h; and a synthetic study of the scoring rule (Section 4.3). The thresholds of test T12 were set before the S3 scan was reported and were not changed afterwards.

**Not looked at by the spec-theorist.** Runs b and c beyond their first and last rows; the probe files beyond their first 12 and last 3 rows; Fenton kinetics files b–f and h–l; S3 beyond its first 200 rows; Fig. 3d values.

**Known after the first text and before any real-data result (A1.4).** Two implementation sessions followed the first text. The first (PR #3, model core) read no dataset file. The second (PR #4, readers) ran the structural check, `check`, on the dataset. That command prints structural facts only: lines, rows and columns read, the span of each file, the seconds removed by each rule of Section 5.4, and the windows kept and skipped. Its table, taken from the body of PR #4, is the only output from the dataset since the first text. For the files in 1 s bins:

| File | Rows | Zero-block s | s after a block | Spike s | First 0.5 h, s | 300 s windows kept/skipped | 1 h bins kept/skipped |
|---|---|---|---|---|---|---|---|
| Fig. 4a run a | 85043 | 0 | 0 | 0 | 1800 | 277/7 | 22/2 |
| Fig. 4a run b | 71170 | 0 | 0 | 0 | 1800 | 231/7 | 18/2 |
| Fig. 4a run c | 62142 | 0 | 0 | 0 | 1800 | 201/7 | 16/2 |
| Fig. 4b file "a" (copy of run c) | 62142 | 0 | 0 | 0 | 1800 | 201/7 | 16/2 |
| Fig. 4b, 0.1 mM ascorbate | 74199 | 187 | 60 | 1 | 1800 | 240/8 | 19/2 |
| Fig. 4b, 1 mM ascorbate | 96583 | 285 | 60 | 1 | 1800 | 314/8 | 26/1 |
| S2 | 63408 | 0 | 0 | 5 | 1800 | 205/7 | 16/2 |
| S3 | 133769 | 0 | 0 | 0 | 0 | 446/0 | 37/1 |

Each of these files has two columns, as many rows read as newline-terminated lines, and an index that advances by 1 s at every row, so its span in seconds equals its row count. The rules may overlap, so the columns of seconds removed do not add. The probe files of runs a, b and c have 5 columns and 284, 238 and 208 rows, spanning 0.083333 h to 23.666667, 19.833333 and 17.333333 h in steps of 299.9988–300.0024 s. Each of the 12 Fenton files has 2 rows of 600 values and an index that advances by 1 s; no exclusion rule was run on them.

The spike column disagrees with the counts quoted in the first text of Section 5.4. Section 5.4 now rules on that (A1.14).

What the table exposes: the length of every file, and so the number of 1 h bins each run brings to the scoring of Section 4.3 (22, 18 and 16 for runs a, b and c); the length of the two detector-off blocks; and that the spike rule removes at most 5 s from any file. It contains no count value, mean, fit or test statistic. The spec-theorist did not open the dataset for amendment 1 and has seen the table only.

The recovery results of PR #3 come from synthetic series and are summarised in Section 4.3.

## B. Borrowed ideas: source, passage, use, and where each analogy fails

The operator asked for two borrowed framings, each checked against its literature. Both survive only in reduced form.

### B.1 Effective-theory modelling

| Element | Source and passage | Use here | Label |
|---|---|---|---|
| Eliminate fast variables | [Feliu2019], abstract: quasi-steady-state "reduction is generally interpreted as a special type of singular perturbation reduction, but in many instances the correspondence is not worked out rigorously, and the QSS reduction may yield incorrect results." [Burgess2007], passage introducing the Wilson action (Eq. 40): one can perform the integration over, "or to 'integrate out'", "the high-energy modes once and for all". | Radical and excited-state concentrations are replaced by their quasi-steady values (Section 2.1). The tool that actually applies is the chemical one, quasi-steady-state reduction; the field-theory "integrating out" is the same idea in another setting. | established as a method; unsupported for this chemistry (C56) |
| A small parameter and a stated order | [Manohar2020], §1: "an EFT has a small expansion parameter δ, known as the power counting parameter. Calculations are done in an expansion to some order n in δ, so that the error is of order δⁿ⁺¹." | Section 2.2 names three small parameters and the order kept in each. | established in its field (C57) |
| Fixed structure, system-specific coefficients | [Lepage1997], §1: "The form of the cutoff lagrangian is independent of the new physics. It is only the numerical values of the couplings … that contain information about the new physics." Also §2.1: effective theories can be designed "directly from low-energy data, with no knowledge of the short-distance dynamics." | Cell composition changes the coefficients G, β, c_μ, not the form of Eq. 2 (Section 2.5). | established in its field; speculative as transferred (C58) |
| Neglected order as an uncertainty | [Furnstahl2015], §II.A: if a series is truncated at order k "the error induced is X₀Δ_k", and "For sufficiently small values of Q, the first omitted term c_{k+1}Q^{k+1} is a good estimate for Δ_k"; §I: "experience, and the principle of naturalness, suggest that the coefficients are typically of order one". | Section 2.4 attaches the first omitted term to every prediction as a model-uncertainty band. | established in its field; speculative as transferred (C59) |
| Failure signals a missing degree of freedom | [Manohar2020], §4.9 (Fermi theory): "The expansion breaks down for p ∼ M_W", the mass of the particle that was left out. | Reshaped, see below. | supported; reshaped (C60) |

Where the analogy fails:

1. There is no Lagrangian, no symmetry and no power-counting rule here. Nothing fixes which terms may appear or guarantees that omitted coefficients are of order one. "Naturalness" is an assumption in Section 2.4, and the uncertainty band inherits that.
2. In an effective field theory the expansion fails because the expansion parameter grows towards one. The 12 h drop is different: the adiabatic parameter stays small through the drop (Section 2.2). What fails is the choice of slow variables. A description in cell density and oxygen alone cannot produce the drop (test T3), so a further slow variable is needed. The borrowed statement is therefore weakened to: a low-order law in a given set of slow variables that fails while its small parameters are still small indicates a missing slow variable. That is ordinary model criticism, and the effective-theory literature adds the discipline of checking the small parameters first.
3. The expansion in the metabolic variable is not small-parameter controlled at all (Section 2.2, item 4). It is a two-coefficient interpolation.
4. No field, coherence or signalling content is implied. "Effective theory" here means separation of time scales and nothing else.

### B.2 Defect relaxation and the low-energy excess in cryogenic detectors

| Element as proposed | What the papers say | Verdict |
|---|---|---|
| Metastable stores created by events, released later | [Nordlund2025], abstract: the excess "is consistent with energy release from long-term annealing events of complex defects that can be formed by any kind of nuclear recoil radiation events." [Romani2024], §II: after cooldown stresses the film, "some of these dislocations will become stuck at 'pinning' sites in a metastable state" and "will later relax through tunneling". [AnthonyPetersen2024], abstract: "relaxation of thermally induced stress between the glue and crystal is the source of these events." | Supported as a family of proposals. The radiation-damage variant is contested as the dominant source: [Armatol2026] irradiated detectors with fast neutrons and conclude their excess backgrounds "are not dominated by neutron damage-induced phonon bursts." (C61, C62) |
| A broad distribution of activation barriers gives non-exponential decay | [Romani2024], §IV: assuming "the probability distribution of η is flat and ranges between 0 and 1", the depinning rate is R(t) ≈ N/(Γt) and "the upset rate falls off with 1/t rather than exponentially." Here η is the exponent of a tunnelling rate, not a thermal activation barrier. [Nordlund2025] does not do this: it fits A·exp(−t/τ) to averaged annealing curves and reports two stages. | Supported in one single-author model, for a flat distribution of a tunnelling exponent. Reshaped accordingly (Section 3). (C63) |
| Non-exponential decay is what is observed | [AnthonyPetersen2024]: "a single exponential does not sufficiently describe the time-dependent rate (χ²/(dof) = 4192/68)"; "A sum of exponentials or a power law … may be a more appropriate fit". [Chang2025]: rates follow t^(−κ) with κ = 0.635 ± 0.009 and "an exponential trend is not a good fit". [Armatol2026]: power law with exponent 0.40 ± 0.03. But [Angloher2022] fits R(t) = A·exp(−t/τ) + C with τ = 149 ± 40 d, and 18 ± 7 d after a warm-up. | Supported, with measured exponents of 0.4–0.64, not the 1 of the flat-distribution model. One collaboration describes its data with exponentials. (C64) |
| Hypotheses are separated by scaling tests | [Chang2025], abstract: "LEE rates scale linearly with substrate thickness", from which the authors argue for a bulk origin. [Angloher2022], conclusion: the excess "does not scale by mass". [AnthonyPetersen2024]: a glued crystal shows a rate "more than two orders of magnitude larger" than an identical suspended one. [Armatol2026] compares "the observed spectral rate scaled to the neutron exposure". [Adari2022] concludes the differences "point towards multiple origins of the excesses". | Supported. This habit is taken over in Section 6. (C65) |
| Release in discrete bursts | True of phonon bursts, which are resolved one by one with an energy each. | Dropped. A photomultiplier in counting mode records single photons with no burst size. The only handle is the Fano factor of 1 s counts, which the spec-coder found at 1.03–1.12, close to Poisson. No burst claim is made. |

Where the analogy fails:

1. **Source term.** In the detector case the store is filled once (at cooldown or irradiation) and then drains. Cells keep producing oxidised intermediates, so the store appears only as a convolution of a source with a kernel (Eq. 5), and its signature is visible only when the source changes abruptly.
2. **Temperature and removal.** The detector stores relax by tunnelling at millikelvin temperatures with no competing sink. At 30 °C in a cell, intermediates are thermally labile and are also removed by enzymes and scavengers without emitting. A fitted kernel therefore describes release and loss together.
3. **Time zero.** Cooldown time is known. The light-exposure history of the medium is not recorded.
4. **Independent knobs.** Detector thickness, mass and mounting stress can be changed one at a time. Here cell number is not measured during the photon runs, oxygen is partly set by the cells themselves, and there are two antioxidant doses with one run each.
5. **What was seen already argues against a large cell-side store.** After 1 mM ascorbate the count rate fell to 223 cps within the first minute after the detector came back and, in the published figure, to about 100 cps within roughly half an hour. A store holding a large share of the emission for hours would not allow that. The defect-relaxation picture is therefore applied in full to the medium transient, where there is a perturbation and no continuing source, and only as a bounded correction to the cell term (Section 3.3).

## 1. Variables

### 1.1 Measured

| Symbol | Meaning | Units | File and column |
|---|---|---|---|
| y_r,j | photon counts in 1 s bin j of bioreactor run r ∈ {a, b, c} | counts | `Fig4/4a/{a,b,c}_bioreactor_yeast-wt-YPD_BAL.csv`, column 2 (column 1 is the bin index in s; ";"-separated, no header) |
| pH_r(t) | medium pH | – | `Fig4/4a/{a,b,c}_bioreactor_yeast-wt-YPD_probes.csv`, column 2 (column 1 is time in h; ";"-separated, decimal comma, 5-min sampling, first row at 0.083 h) |
| pO2_r(t) | oxygen probe reading | arbitrary units, scale differs between runs | same files, column 3 |
| stir_r(t) | stirring speed | rpm | same files, column 4 (inferred, see note) |
| Temp_r(t) | medium temperature | °C | same files, column 5 |
| y_asc,j | counts, ascorbate runs (0.1 mM, 1 mM) | counts | `Fig4/4b/b_bioreactor_yeast-wt-YPD_0p1mM-asorbic-acid.csv`, `Fig4/4b/c_bioreactor_yeast-wt-YPD_1mM-ascorbic-acid.csv`, column 2 (","-separated). No probe files exist for these runs. |
| y_med,j | counts, YPD medium without cells, in the bioreactor | counts | `Supplementary/S2_BAL-YPD.csv`, column 2 |
| y_flask,j | counts, flask culture with glucose re-supply | counts | `Supplementary/S3_BAL,growth_glucose-injection.xls` (tab-separated text), column 2 |
| y_F,k,j | counts after H₂O₂ injection into FeSO₄ solution with 0, 10⁷, 10⁸, 10⁹ cells mL⁻¹ in water, files k = a…l (three per concentration) | counts | `Fig3/Fig3ab_kinetics/*.csv`, row 2 (row 1 is the bin index in s) |
| N_S4(t), Glc_S4(t) | cell concentration (Coulter counter, 3–9 µm) and glucose in a separate bioreactor growth run | cells mL⁻¹, mM | `Supplementary/S4_glucoseXgrowth.xlsx`, Sheet2 (23 data rows, 0–23.6 h): columns 3 and 5 against column 2 (h) |

Notes:

- No column in any file is labelled by the authors. The paper states only that "pH, pO₂, and temperature" were measured by the bioreactor's probes and plots pO₂ in "[a.u.]". The assignment of probe columns 2, 3 and 5 follows from their ranges (pH 7.0–7.4 falling to 5.5; temperature settling at 30 °C). Column 4 stays at 177–179, which matches the stated 180 rpm stirring; that assignment is our inference (spec-coder's check against the paper, the Zenodo description and the supplement).
- `Fig4/4b/a_bioreactor_yeast-wt-YPD.csv` is byte-identical to run c of Fig. 4a. It is not an independent control.
- **Cell density was not measured during any photon run** (C67). S4 is a different run, not paired with a, b or c, and the supplement calls it "subject to a large deviation". All S4 numbers in this document are from Sheet2: the count rises from 4.75×10⁵ at t = 0 to a plateau of 1.1–1.4×10⁸ cells mL⁻¹ from 17.6 h, with non-monotonic scatter between 3 and 13 h, and glucose is still 46 mM when the count first reaches the plateau. Sheet1 repeats rows 3–23 of Sheet2 with every time reduced by 2.21 h, so the same plateau starts at 15.4 h there; which time axis is right is not stated. Within Sheet1 alone the growth factor would be 1.2×10⁸/7.5×10⁵ = 160.

### 1.2 Controlled (from [Vahalova2021], Methods)

| Symbol | Meaning | Value |
|---|---|---|
| N₀ | cell concentration at inoculation | 5×10⁵ cells mL⁻¹ |
| V | culture volume | 750 mL |
| – | medium | YPD (1 % yeast extract, 2 % peptone, 2 % glucose), 75 µL polypropylene glycol antifoam |
| – | aeration, stirring, temperature set point | about 1 L min⁻¹ air, 180 rpm, 30 °C |
| a₀ | ascorbate dose at injection | 0, 0.1, 1 mM |
| – | Fenton reagents (Fig. 3a,b files) | 0.5 mM FeSO₄, 2.5 mM H₂O₂ |
| N_F | cells in the Fenton dish | 0, 10⁷, 10⁸, 10⁹ cells mL⁻¹ in 3 mL water |
| – | detector | Hamamatsu H7360-01 photon-counting module, 300–650 nm |

### 1.3 Hidden

| Symbol | Meaning | Units | How it enters |
|---|---|---|---|
| u_r(t) | cell density as a fraction of its final value, N/N_max | – | latent growth curve, Eq. 3 |
| φ_r(t) | specific growth rate as a fraction of its early value | – | function of u, Eq. 3 |
| – | the resource whose exhaustion stops growth | – | not modelled separately; its identity is open (Section 7) |
| y(t) | concentrations of radicals and excited states | – | eliminated, Section 2.1 |
| s(k,t) | density of stored intermediates with release rate k | cps per unit k | Section 3; used for the medium transient only |
| a(t) | ascorbate concentration after injection | mM | Section 4.4 |
| D, b_∞ | detector dark rate; steady emission of aerated medium | cps | only their sum F is used |
| – | light-exposure history of medium and vessel before each run | – | sets A_r, T_e, t₀ in Eq. 6 |
| – | absolute oxygen concentration | µM | pO₂ gain per run is unknown |
| – | spectrum of the emission | – | not measured; folded into G (Section 5) |

## 2. The effective emission law

### 2.1 Eliminating the fast chemistry

Let x(t) be the slow variables (cell density, growth state, oxygen, antioxidant) and y(t) the concentrations of radicals and excited states. Write the kinetics as

```
dx/dt = f(x, y)            slow
τ_p · dy/dt = g(x, y)      fast, τ_p = relaxation time of the prompt chain   [s]
```

With y*(x) defined by g(x, y*) = 0, the photon source of the prompt chain is σ(t) = Φ(x(t), y*(x(t))) up to corrections of relative size ε (Section 2.2). This is the quasi-steady-state reduction. Its validity is assumed, not derived: [Feliu2019] warn that the reduction can fail when the conditions of singular perturbation theory are not checked, and the rate constants needed to check them inside cells do not exist (review C05).

The reduction is illustrated, not derived, by the smallest scheme with the accepted emitters (review C01):

```
initiation          → R•                 rate r_i per cell
R• + O2             → ROO•               k_O
R•                  → non-radical        k_s
ROO• + ROO•         → emitter (yield Y_x) + products     k_t
ROO• + scavenger    → non-radical        k_q (lumped first order)
```

Units: r_i in radicals per cell per second; k_O and k_t in M⁻¹ s⁻¹; k_s and k_q in s⁻¹; Y_x, the number of excited states formed per recombination, is dimensionless; O is the oxygen concentration in M; K_O = k_s/k_O is in M. None of these is fitted or used numerically.

At quasi-steady state the fraction of R• captured by oxygen is O/(O + K_O), and the emission per cell is proportional to k_t[ROO•]². Two limits follow. If recombination is the main sink of ROO•, emission is linear in the capture flux. If scavenging is the main sink, emission is quadratic in it. The logarithmic sensitivity β = ∂ln(emission)/∂ln(O) is K_O/(O + K_O), between 0 and 1, in the first limit and twice that, between 0 and 2, in the second. This is the only use made of the scheme: it gives the form "first order in the logarithm of oxygen" and a mechanistic range 0 ≤ β ≤ 2 (speculative; the scheme is illustrative and review C09 found no measured oxygen dependence in cells).

### 2.2 Small parameters and orders kept

| # | Parameter | Definition | Size in the bioreactor runs | Order kept |
|---|---|---|---|---|
| 1 | ε, time-scale separation | ε(t) = τ_p·\|d ln σ/dt\| | τ_p ≲ 10 s is assumed (speculative: in Fenton file "a" the count rate halves within 1–2 s of its peak; that is water, not growing culture). The fastest slow change is the drop, an e-fold in roughly 10 min, so ε ≲ 0.02; during growth ε ≈ 10⁻³. The injection of ascorbate is not slow and is excluded. | zeroth. Emission that is not fast would need the store term of Section 3.3, which this dataset cannot constrain. |
| 2 | δ_O, oxygen deviation | δ_O(t) = \|ln o_r(t)\|, with o_r = pO2_r/pO2_r,ref and pO2_r,ref the mean reading over 1 h ≤ t ≤ 2 h | up to about 0.4 before the drop in run a (reading 67–103); about 1 in run b (reading 13–57) | zeroth in rungs L0 and L1; first in ln o in L2, written as the power law o^β so that the factor stays positive |
| 3 | δ_N, density | δ_N = N/N_×, where N_× is the density at which cells affect each other's emission through shared medium or turbidity | not small at the end of growth: the Fenton response stops rising between 10⁸ and 10⁹ cells mL⁻¹ [Vahalova2021], and the culture ends near 1.2×10⁸ (S4) | first (emission linear in N). The N² term is listed in Section 7 as not identifiable. |
| 4 | growth state | φ ∈ [0, 1] | changes by order one at the drop | no small parameter. Two coefficients interpolate between growing and arrested cells (Eq. 2). |

### 2.3 The law

Expected count rate in run r:

```
C_r(t) = F + A_r·ℓ(t) + S_r(t)                                                (1)

σ_r(t) = G_r · u_r(t) · [ (1 − c_μ) + c_μ·φ_r(t) ] · o_r(t)^β                   (2)

du_r/dt = μ₀ · u_r · φ_r ,   φ_r = (1 + κ)(1 − u_r) / (1 + κ − u_r) ,   u_r(t_½,r) = 1/2      (3)

S_r(t) = σ_r(t)                                             every rung                      (4)
S_r(t) = (1 − f_s)·σ_r(t) + f_s·∫₀^∞ σ_r(t − τ)·K_c(τ) dτ    store extension, not on the ladder   (5)
```

ℓ(t) and K_c(τ) are defined in Section 3. Eq. 3 has the closed form (1 + κ)·ln u − κ·ln(1 − u) = (1 + κ)·μ₀·(t − t_c), with t_c fixed by u(t_½) = 1/2. For κ → 0 growth is exponential at rate μ₀ and stops abruptly; for large κ it is logistic.

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| C_r(t) | expected count rate | cps | – | model output |
| F | floor: dark rate plus steady medium emission | cps | established that both exist (review C47, C49); their separation is unsupported (no dark file in the dataset) | fitted on S2, then fixed for every bioreactor file |
| A_r | amplitude of the light-exposure transient at t_ref = 0.5 h | cps | supported [Vahalova2021, Fig. S2 and text] | fitted per run |
| ℓ(t) | shape of the transient, ℓ(t_ref) = 1 | – | speculative (form), Section 3.2 | shape fitted on S2 |
| σ_r(t) | prompt cell source | cps | – | Eq. 2 |
| G_r | net cell count rate the run would show at u = 1, φ = 1, o = 1 | cps | supported that emission rises with cell number [Vahalova2021]; linearity is an assumption (Section 2.2, item 3) | fitted per run. G_r lumps yield, spectral overlap, collection efficiency and N_max; none is separable. |
| u_r(t) | relative cell density | – | speculative as a latent curve; not measured | Eq. 3 |
| μ₀ | early specific growth rate | h⁻¹ | supported that growth is near-exponential before arrest (S4, one unpaired run) | fitted on run a; identified only if emission is linear in N |
| κ | sharpness of growth arrest (0 = abrupt) | – | speculative | fitted on run a |
| t_½,r | time at which u = 1/2 | h | – | fitted per run (absorbs lag and inoculum differences) |
| φ_r(t) | relative specific growth rate | – | – | Eq. 3 |
| c_μ | growth-coupled share of per-cell emission: 0 = emission follows cell number, 1 = emission follows growth rate dN/dt | – | speculative. It encodes the untested hypothesis of [Vahalova2021] that emission is proportional to active biomass times a per-biomass rate, with activity "demonstrated by the cell growth-rate" (C68). | fitted on run a (rung L1); 0 in L0 |
| β | first-order oxygen coefficient, ∂ln σ/∂ln o | – | speculative. Oxygen removal lowers emission (review C08, established); the shape is unconstrained (review C09). Mechanistic range 0–2 (Section 2.1). | fitted on run a (rung L2, on top of L1); 0 below |
| o_r(t) | oxygen reading relative to the run's own reference | – | unsupported assumption: the probe zero is correct and only the gain is unknown. With the power-law form a gain error only rescales G_r. | probe column 3 divided by its mean over 1–2 h, on the bin grid as fixed below (A1.6) |
| f_s | share of cell emission that passes through a store | – | speculative (Section B.2) | not fitted: not identifiable here (Sections 3.3, 7); 0 on the ladder |
| K_c(τ) | release kernel of the store | s⁻¹ | speculative | Eq. 8; not fitted |
| N_max/N₀ | growth factor, used only in test T5 | – | supported (S4: 4.75×10⁵ → about 1.2×10⁸ cells mL⁻¹, one unpaired run) | taken from S4: 240, uncertain by a factor 2 |
| τ_p | relaxation time of the prompt chain | s | speculative | assumed ≤ 10 s; used only for the band in Section 2.4 |

**Fit domain (A1.5).** Every fit of Eqs. 1–3 searches inside μ₀ > 0, κ ≥ 0, 0 ≤ c_μ ≤ 1, A_r ≥ 0 and G_r ≥ 0. The S2 calibration adds F ≥ 0, T_e > 0 and t₀ ≥ 0. β has no bound. A point at which C is not finite and positive in some bin is outside the domain. Each bound follows from a definition above. κ ≥ 0 keeps φ in [0, 1] (Section 2.2, item 4) and is what the closed form of Eq. 3 assumes. c_μ is defined as a share with 0 and 1 as its two named ends, and above 1 the bracket of Eq. 2 turns negative once growth has slowed enough. A_r, G_r and F are count rates, and a negative G_r would let rung L0 fall while u rises, which Section 4.1 rules out ("rise and plateau"). T_e is a duration and t₀ a delay. β stays free because T9 (iv) asks whether β̂ lies in [0, 2], and a bound would answer that by construction. A fitted value that lies on a bound is reported as lying on the bound. Alternative not taken: c_μ, A_r and G_r free in sign.

**Oxygen reading on the bin grid (A1.6).** pO2_r,ref is the arithmetic mean of the raw probe samples whose time satisfies 1 h ≤ t ≤ 2 h, both ends included. It is not a mean of binned values. o_r at a bin centre is the probe reading interpolated linearly between the two samples that bracket the centre, divided by pO2_r,ref; a centre that falls on a sample time takes that sample. A bin centre outside the span of the probe file is an error and is not extrapolated. Runs without a probe file have o_r = 1. Alternative not taken: the mean of the probe samples inside each bin, which needs a convention for samples on a bin edge. One consequence bears on rung L2. With samples every 5 min from 0.083333 h, the centre of each 1 h bin falls on a sample time, so o_r in a 1 h bin rests on a single reading where the alternative would average twelve or thirteen. A single reading carries more 5-min-scale noise than such a mean. To the extent that the probe has such noise, it weakens rung L2; T9 (iii) already carries a low-power warning, and this adds to it.

### 2.4 The neglected order as a model uncertainty

Following [Furnstahl2015], the first omitted term in each small parameter is attached to every prediction of C_r(t) as a band:

```
U_r(t)² = ( τ_p · dσ_r/dt )²  +  ( c̄ · δ_O(t)^(n_O+1) · σ_r(t) )²          (cps²)
```

where n_O is the oxygen order kept (0 in L0 and L1, 1 in L2) and c̄ = max(1, |β̂|) is the assumed natural size of an omitted coefficient (speculative: nothing here guarantees order-one coefficients). The first term is the leading correction to adiabatic following. U_r is reported with every predicted curve and is used to judge whether a misfit is larger than the model's own stated ignorance. It is **not** used as a weight when rungs are compared (Section 4.3), because rungs would then be scored with different error bars.

(A1.25) For the band, τ_p is 10 s, the assumed upper limit and the only value this document gives. U_r is reported at the centres of the 1 h bins, for the rung whose curve is reported, with σ_r, o_r and β̂ of that fit. dσ_r/dt at a bin centre is the difference of σ_r at the two neighbouring bin centres divided by the time between them; at the first and last bin the one-sided difference is used. On this grid the band shares the limit named in Section 11 for the bin that holds the drop. The band decides no test.

### 2.5 Cell composition

For another cell type or medium the structure of Eqs. 1–5 is kept and the coefficients change: G (yield, lipid substrate, pigments; review C39–C44), β (oxygen affinity of the radical capture step), c_μ (how strongly emission follows growth), the store parameters where they can be measured (lability of intermediates, antioxidant capacity; review C42), F and ℓ (medium). This is a statement of intent for later work. Nothing in the yeast dataset tests it, and no coefficient is claimed to transfer.

## 3. Relaxation kernel for transients and backgrounds

### 3.1 Store with a spread of release rates

A perturbation or a continuing source fills stores with release rate k at rate σ(t)·w(k), where w is the normalised distribution of rates. Each store releases at rate k:

```
∂s(k,t)/∂t = σ(t)·w(k) − k·s(k,t)
emission through the store = ∫ k·s(k,t) dk = ∫₀^∞ σ(t − τ)·K(τ) dτ ,     K(τ) = ∫ w(k)·k·e^(−kτ) dk         (7)
```

s(k,t) has units of cps per unit k, k and τ⁻¹ are in s⁻¹, and ∫K dτ = 1. For a rate distribution uniform in ln k between k_min and k_max, which is the same as a flat distribution of barrier heights (or of a tunnelling exponent, as in [Romani2024], Eq. 5–6, with k_max ↔ ν_D and ln(k_max/k_min) ↔ Γ),

```
K₁(τ) = [ e^(−k_min·τ) − e^(−k_max·τ) ] / [ τ·ln(k_max/k_min) ]            (8)
```

which is 1/τ between the cut-offs. A single store is the special case K(τ) = k·e^(−kτ).

### 3.2 Medium-only signal and the start of every run

[Vahalova2021] report a decaying signal from YPD alone after preparation under room light. Model: the medium was exposed for an effective duration T_e ending a time t₀ before the file starts, and no source acts afterwards. Integrating Eq. 8 over the exposure, for times inside the cut-offs,

```
ℓ(t) = ln[ 1 + T_e/(t + t₀) ] / ln[ 1 + T_e/(t_ref + t₀) ] ,     t_ref = 0.5 h          (6)
```

so that the transient in Eq. 1 is A_r·ℓ(t). It falls logarithmically for t ≪ T_e and as 1/t for t ≫ T_e.

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| T_e | effective duration of the light exposure | h | speculative | fitted on S2, then fixed |
| t₀ | delay between end of exposure and file start | h | speculative | fitted on S2, then fixed |
| k_min, k_max | cut-offs of the rate distribution | s⁻¹ | speculative | for ℓ: assumed outside the observed window, not fitted. For K_c: k_max = 1/(300 s); k_min not fitted. |

Limits of this choice, stated before fitting:

- The form of Eq. 6 was chosen after seeing the S2 window means in Section A, which fall by roughly equal steps per factor of three in time over the first hours. On S2 it is a description, not a prediction.
- The spec-coder's synthetic check (Section 7) shows that S2 can reject a single exponential but cannot separate Eq. 6 from two discrete stores unless per-bin systematics are below about 1 %. The claim "a broad distribution of barriers is required" is therefore **not identifiable on S2** and is labelled speculative. Eq. 6 is preferred only because it has two shape parameters where two exponentials have three.
- Whether the signal is light-induced delayed luminescence, autoxidation of the medium, or both is open. [Vahalova2021] suggest "slowly fading auto-oxidation" of YPD for the early oxygen decline. The temperature also settles during the first 0.5 h. Fits therefore start at t = 0.5 h. (A1.12, A1.15) This is a lower bound: no fit uses data from before 0.5 h (Section 5.4). The fits of T1 and the fit of Â_r in T5 begin at 0.5 h (Section 4.5). The 1 h-bin fits of Section 4.3, the S2 calibration among them, begin at 1 h, because the bin from 0 to 1 h fails the 80 % rule.
- The shape is assumed the same in every run, with only A_r free. The start level varies about eightfold between runs (about 200 cps in run a, about 1600 cps in run c). If preparation differed in duration and not only in intensity, T_e differs and the assumption fails. Test T2 checks it.

### 3.3 Store for the cell term

For cells the source never stops, so a store would show itself only through Eq. 5. K_c is Eq. 8 with k_max = 1/(300 s), so that the store describes only delays longer than the 5-min analysis bin and everything faster counts as prompt. Its parameters would be f_s and k_min.

**The store is not a rung of the ladder.** In the spec-coder's synthetic study a true store share of 0.3 or 0.6 was never detected by the rule of Section 4.3 (0 of 16 and 0 of 8 replicates): after the drop a store tail trades against the arrested-cell share 1 − c_μ. Eq. 5 is therefore specified but not fitted, and f_s and k_min are listed as not identifiable (Section 7).

What the dataset can give is a bound, from the one event where the source is switched off chemically. The fall to 223 cps in the first minute after 1 mM ascorbate, from 1522 cps, already suggests that under about 10 % of the net signal is stored for longer than a few minutes, if ascorbate removes the source and not the store. Test T10 states this as a bound at 0.5–1 h.

### 3.4 Fenton transients

After H₂O₂ injection the photon rate decays over hundreds of seconds. Three descriptions are compared file by file with a single form, y(t) = B + A·(1 + t/t_s)^(−p), where t is the time since the peak bin and B is the pre-injection mean:

- a single first-order store predicts an exponential, which this form cannot mimic over 2.5 decades;
- a store with a flat spread of barriers predicts p near 1 or below (Eq. 8; the detector literature finds 0.4–0.64, Section B.2);
- radical–radical recombination as the rate-limiting step, with emission proportional to [ROO•]², predicts p = 2, and a late-time level that does not depend on the initial amplitude.

Disclosure: in file "a" the theorist saw the first 30 s after injection; the values are roughly consistent with p ≈ 0.8. That is a reading of printed numbers, not a fit.

Limit: the Fenton reagents keep reacting after injection, so the decay is a source convolved with a kernel, not a kernel alone. A power law here does not establish a barrier distribution.

## 4. Ladder of nested models

### 4.1 Rungs

All rungs share Eq. 1, the floor F, the transient shape ℓ and the latent growth curve of Eq. 3. Each rung frees one ingredient.

| Rung | Added ingredient | Freed shape parameters | Null value | What it can do that the rung below cannot |
|---|---|---|---|---|
| L0 | cell density only | μ₀, κ | – | rise and plateau |
| L1 | growth coupling (the missing slow variable) | c_μ | 0 | fall when growth stops while density stays high |
| L2 | oxygen at first order in ln o | β | 0 | modulate the signal with the probe reading |

Per-run nuisance parameters in every rung: A_r, G_r, t_½,r. Because cell density is latent, "density only" means "a monotonic growth curve with free rate, sharpness and timing". L0 cannot be driven by measured density for these files.

A rung that fails the rule in Section 4.3 is dropped: its parameter is returned to the null value before the next rung is tested. (A1.7) If L1 fails, c_μ returns to 0 and the oxygen term is tested on top of L0, with β free and c_μ = 0. That combination is not one of the named rungs; it is written L0+β here. Its outcome under the rule decides T9 (iii). Whatever the outcome for L1, T9 (iv) takes β̂ from the fit to run a with c_μ and β both free, because its text says "with growth coupling present"; if L1 has failed, that fit is made for T9 (iv) alone and is not scored on runs b and c. If L0+β earns its place, T9 (iii) is scored as failed, and the result is reported together with the finding of the next paragraph, that this combination accepted a spurious oxygen term in 16 of 16 synthetic replicates. It is then not, by itself, read as evidence of an oxygen effect.

**Order.** Growth coupling is tested before oxygen. The first draft had the opposite order, and the spec-coder's synthetic study showed why that is wrong: with no oxygen effect in the truth, an oxygen term tested directly on top of L0 was accepted in 16 of 16 replicates, with fitted β of 1.5–1.7, because o^β with the real probe shapes can imitate the drop. Tested on top of growth coupling, the same term was accepted in 0 of 16. Test T3 covers the excluded combination (density with oxygen, no growth coupling) without a fit.

**Not on the ladder.** The store for the cell term (Section 3.3) and the N² density term (Section 7), because neither can be told apart from the rungs above at this dataset's noise level.

### 4.2 Fitted and held-out files

| Role | Files | What is estimated |
|---|---|---|
| Calibration | S2 | F, T_e, t₀; the systematic level s (Section 4.3) |
| Calibration | run a (photon and probe files) | μ₀, κ, c_μ, β; nuisances A_a, G_a, t_½,a |
| External constant | S4 | N_max/N₀ for test T5 only |
| Held out | runs b and c (photon and probe files) | only A_r, G_r, t_½,r are fitted; every shape parameter is frozen from run a |
| Held out | ascorbate runs (0.1 mM, 1 mM) | only A, G, t_½ fitted on data before the injection gap, plus the antioxidant parameters of Section 4.4 |
| Held out | S3 | nothing fitted (test T12) |
| Held out | Fenton kinetics files a–l | descriptive per-file fits only (tests T6–T8); no ladder model |

Run a is the calibration run because its oxygen reading is least collinear with the growth curve among runs with a normal probe scale (spec-coder: correlation of N with N·z is about 0.5 in run a, 0.9 in run b, 0 in run c).

(A1.20) For an ascorbate run, "data before the injection gap" are the 1 h bins of Section 4.3 that end at or before t_inj, the start of the zero-count block: bin i is used if (i + 1) h ≤ t_inj. The bin that holds the injection is left out even where it passes the 80 % rule, because part of it lies after the injection. Alternative not taken: cutting that bin at t_inj, which needs a rule for a partial bin. No statistic of Section 6 uses this fit: T10 and T11 are computed from ȳ, F, t_inj and t_d alone. It is a convention for the fit of Section 4.4 and changes no test.

### 4.3 Scoring and the rule for earning a place

- Data are averaged in 1 h bins from t = 1 h to the end of the file, after the exclusions of Section 5.4. (A1.15) Bins are aligned to the file start: bin i covers file time i h to i + 1 h. The bin from 0 to 1 h loses half its seconds to the 0.5 h rule and is skipped, which is why scoring starts at 1 h. The datum of a bin is the mean count rate over its surviving seconds.
- Weights: var_i = C_i/Δ_i + (s·C_i)², with Δ_i the live seconds in bin i and s a fractional systematic level, independent between 1 h bins. **s = 0.05, fixed now.** If the 1 h-bin residuals of S2 about its fitted Eq. 1 have a fractional RMS above 0.05, s is raised to that value before any cell run is scored. (A1.8) C_i is the model rate of Eq. 1 in bin i, not the observed mean, here and wherever this variance is used with another value of s. (A1.9) The model is evaluated at the nominal centre of the bin, t = i + 0.5 h, with o_r taken there (Section 2.3). It is not averaged over the bin. (A1.11) s is defined at the level of the 1 h bin: it is the fractional standard deviation of a 1 h-bin mean about the model. (A1.12) The S2 calibration is a fit of this kind: Eq. 1 with S = 0 and free F, A_S2, T_e and t₀, on the 1 h bins of S2 from 1 h, with these weights at s = 0.05. It supplies the F, T_e and t₀ used everywhere else, Section 6 included, and its residuals give the fractional RMS just named. Fit (ii) of test T1 has its own bins and its own s, and decides T1 only. (A1.24) The fractional RMS is the square root of the plain mean, over the 1 h bins of S2, of [(ȳ_i − C_i)/C_i]², with C_i the fitted model; no correction is made for the four fitted parameters. If s is raised, the raised value is used in every fit of a cell run under this section; the S2 calibration is not repeated with it, and T1 and T7 keep the s they name.
- χ²_h(L) is the weighted sum of squared residuals of rung L on held-out run h, with shape parameters frozen from run a and the three nuisances fitted on run h.
- **Rule.** A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs. The rung under test is added on top of the best accepted rung. (A1.10) "Falls in each of the two runs" means that χ²_h of the rung under test is strictly below that of the best accepted rung, for h = b and for h = c; neither fall needs a minimum size. "By at least 9" includes 9.
- Secondary, reported but not decisive: the same procedure with run b, then run c, as the calibration run; and the in-sample likelihood ratio on run a. (A1.24) These are part of the first real-data run. With run b as the calibration run, runs a and c are scored; with run c, runs a and b. The in-sample likelihood ratio is reported as the fall of this section's χ² on run a from each rung to the rung tested on top of it; no second objective is defined. The search is the merged simplex, unchanged. ĉ_μ of T9 (ii) is the value from the L1 fit to run a, with β = 0.

Why this rule: the spec-coder simulated three runs with Poisson noise times a correlated multiplicative systematic of 2–5 % (correlation time 1 h). With 5-min bins a spurious oxygen term was accepted in 97–100 % of replicates by an in-sample χ² difference test, whatever the weighting. With 1 h bins and the true systematic level as a floor the false-positive rate fell to 12–25 %, and an oxygen modulation of 10 % per standard deviation of pO₂ was detected in 75 % of replicates at 5 % systematics. Shot noise is 0.2–0.6 % per 5-min bin and is not the limit. In-sample comparison therefore cannot tell the rungs apart honestly; frozen-parameter prediction of held-out runs can, coarsely.

The spec-coder then simulated this rule itself, with Eqs. 1–4 as written, the real probe shapes as o_r, growth coupling of 0.9 in the truth, and correlated systematics of 2, 5 and 8 %:

| Truth | L1 (growth coupling) accepted | L2 (oxygen) accepted |
|---|---|---|
| β = 0, systematics 2, 5 or 8 % | 16 of 16 at each level; ĉ_μ = 0.90 | 0 of 16 at each level |
| β = 0.3, systematics 5 % | – | 0 of 16 |
| β = 1.0, systematics 5 % | – | 4 of 8 |

Reading: the rule separates L1 from L0 reliably and does not accept a spurious oxygen term in this order. It detects a real oxygen effect only if β is about 1 or more. A verdict "L2 does not earn its place" therefore means "β is below about 1", not "oxygen has no effect".

How coarse: there are two held-out runs. The rule can show that a rung fails to transfer; it cannot give a significance level.

**The recovery check in the repository (A1.6, A1.11, A1.12).** The check of Section 9, item 6, as merged in PR #3, generates three synthetic runs on the 1 h grid, with bins centred at 1.5 to 19.5 h, from Eqs. 1–4 with c_μ = 0.9, and fits them with the model evaluated at the same bin centres. Each count is a Poisson draw whose mean is the model rate times (1 + ε) times 3600 s. The systematic thus multiplies the rate before the draw, which is the variance model above; multiplying the drawn count instead would also rescale the shot noise. ε is drawn once per 1 h bin, with standard deviation 0.05 and a correlation of e⁻¹ between neighbouring bins. A continuous process with a standard deviation of 5 % and a 1 h correlation time, averaged over each bin, would have a bin-level standard deviation of about 4.3 % and a neighbour correlation of about 0.54; that reading was not taken, because s is defined per bin. F, T_e and t₀ are held at their synthetic truth, so the check does not carry the uncertainty of the S2 calibration into the rung outcomes. The oxygen series is synthetic: (1 − d·u·φ)·(1 + w), divided by its value in the bin from 1 to 2 h, with w drawn like ε at a standard deviation of 0.1. No probe file is read.

Results at seed 1 with 8 replicates per case, rerun for amendment 1: for β = 0, ĉ_μ = 0.887–0.921, L1 accepted in 8 of 8 and L2 in 0 of 8; for β = 1.0, L2 accepted in 6 of 8. PR #3 reports further runs that are not reproduced here: over seeds 1–10 with β = 0, ĉ_μ = 0.869–0.956, L1 accepted in 80 of 80 and L2 in 0 of 80; and for β = 1.0, L2 accepted in 65 of 80 with the fluctuation w and in 7 of 80 without it. The 6 of 8 cannot be set beside the 4 of 8 in the table above, which used the real probe shapes. The two PR #3 counts show that the power of rung L2 depends on how much of the oxygen variation is independent of growth. The reading "β is below about 1" for a failed L2 still rests on the spec-coder's study alone.

### 4.4 Antioxidant module (ascorbate files only)

Applied to the best accepted rung. After injection at t_inj the source is multiplied by Q:

```
σ → σ·Q(t) ,   Q = 1/(1 + a/a_h) ,   da/dt = −χ·σ_unquenched(t)·(1 − Q) ,   a(t_inj) = a₀          (9)
```

| Symbol | Meaning | Units | Label | Source or fitted |
|---|---|---|---|---|
| a(t) | ascorbate concentration | mM | – | hidden |
| a₀ | dose | mM | – | 0.1 or 1 (controlled) |
| a_h | concentration that halves the source | mM | speculative (competitive scavenging; the paper offers only a verbal account) | fitted on the 0.1 mM run |
| χ | ascorbate consumed per count of intercepted source | mM per count | speculative | fitted on the 0.1 mM run |

σ_unquenched is σ of Eq. 2 before multiplication by Q. A store, if present, is assumed not to be quenched. Section 7 explains why this module is close to untestable with two runs.

(A1.22) The first real-data run does not fit this module, and it does not fit the ascorbate runs at all: neither A, G and t_½ on the bins before the gap (Section 4.2) nor a_h and χ. From the ascorbate files it computes T10, T11 and T13 only, which need ȳ, F, t_inj and t_d. The reasons are these. No test of Section 6 and no quantity that Section 4.3 has reported uses a_h or χ. Section 7 lists them as not identifiable. And a fit of Eq. 9 needs an integration scheme, a choice of bins after the gap and starting points, none of which this document fixes. This sets aside, for the first run, what Section 4.2 lists for these files; it removes nothing from the specification. If the module is fitted later, an amendment fixes those conventions first, and the output is descriptive and decides no test. Alternative not taken: fitting it in the first run as a descriptive result.

### 4.5 Fits that Section 6 uses outside the ladder

**Logarithmic bins of T1 and T7 (A1.18).** Tests T1 and T7 name a number of logarithmic time bins and a value of s. The first text fixed nothing else about these fits. The rest is fixed here.

- Edges. The M bins are equal in ratio: e_m = t_lo·(t_hi/t_lo)^(m/M) for m = 0 to M. For T1, M = 30, the time is file time, t_lo = 0.5 h and t_hi is the end of the file, which is its row count in seconds. For T7, M = 25, the time is the time since the peak bin, t_lo = 1 s and t_hi = 400 s.
- Rows. In T1 the time of row k is its centre, k + 0.5 s. In T7 the time of row k is t = k − k_p, where k_p is the peak bin (Section 3.4), and the rows used are those with t = 1 to 400 s. A row belongs to the bin with e_m ≤ t < e_(m+1); the last bin also takes t = t_hi.
- Datum. The mean count rate over the surviving rows of the bin, with Δ their number. The 80 % rule of Section 5.4 counts against the number of rows that fall in the bin. A bin in which no row falls is dropped.
- The 25 bins of T7. The ratio of neighbouring edges is 400^(1/25) ≈ 1.27, so the first bins are narrower than 1 s. With rows at whole seconds, the second and the fourth bin (1.27–1.61 s and 2.05–2.61 s) hold no row, in every file. The 25 bins stay as registered and 23 of them carry data. In T1 on S2 the narrowest bin is about 227 s wide and no bin is empty.
- Model value. C of a bin is the mean of the model over the surviving rows of the bin, each row taken at its own time. No single time stands for a bin. This differs from the 1 h bins of Section 4.3, where the merged code had already fixed the bin centre; here no code had fixed anything.
- Weights. The variance of Section 4.3 with this C, and with the s that the test names: 0.02 in T1, 0.05 in T7.
- Free parameters. T1 (i): F, A and τ. T1 (ii): F, A, T_e and t₀, in a fit of its own (Section 4.3). In T7, B is not fitted: it is the mean of the 10 bins before the jump (Section 6.1), as Section 3.4 says. The power law has free A, t_s and p; the exponential has free A and τ.
- Degrees of freedom. dof is the number of bins that carry data minus the number of free parameters: 26 for T1 (ii) and 27 for T1 (i) if all 30 bins pass the 80 % rule, 20 for the power law of T7 and 21 for its exponential.
- Domain. F ≥ 0, A ≥ 0, τ > 0, t_s > 0, T_e > 0 and t₀ ≥ 0; p has no bound, because it is the quantity T7 tests; C finite and positive. A value on a bound is reported as on the bound (Section 2.3).
- Search. The simplex of Section 9, item 4, from three starting points committed as that item requires.

Alternatives not taken: the model at the geometric or arithmetic centre of a bin; B as a free parameter in T7; merging the empty bins of T7 into their neighbours, or moving the edges so that all 25 hold a row.

**Transient amplitude and slope of T5 (A1.19).** T5 says that Â_r is "fitted on 0.5–2 h" and does not say with what model, windows or weights. Â_r is the least-squares amplitude of F + A·ℓ(t) on the consecutive 300 s windows whose centres lie between 0.5 h and 2 h. F, T_e and t₀ are those of the S2 calibration (Section 4.3), ℓ is taken at the window centre, and the windows have equal weight, so that Â_r = Σ ℓ_i·(ȳ_i − F) / Σ ℓ_i². A is the only free parameter. The cell source is not part of this fit, because T5 names no other fitted quantity. If the sum is negative, Â_r = 0 and is reported as on its bound (Section 2.3). λ_r is then the unweighted least-squares slope over the consecutive windows whose centres lie in [t_d − 3 h, t_d − 0.5 h], with ℓ again at the window centre. If the argument of the logarithm is not positive in one of these windows, no window is dropped and λ_r is reported as not computable for that run.

Alternatives not taken: the weights of Section 4.3, which need a value of s that T5 does not name; a joint fit of the transient and a growing cell term, which adds parameters that T5 does not name; and the A_r of the ladder fit, which is not a fit on 0.5–2 h. What the reading neglects, and in which direction: where the cells already emit between 0.5 h and 2 h, this Â_r is too large and too much transient is subtracted. The excess weighs most at the early end of the slope interval, where the net rate is lowest, so λ_r and Λ_r come out higher. That is the direction of a pass of T5. Section 6.2 says of runs a and b that their transient is no larger than the cell signal by 2.5 h, so the effect cannot be assumed small there.

**A statistic that cannot be evaluated (A1.21).** If a formula of Section 6 asks for the logarithm of a number that is not positive, or for a division by zero, nothing is dropped, floored or replaced. The statistic is reported as not computable, together with the values that made it so. This covers λ_r in T5 (above); q in T6, if the ratio of the two differences of group means is not positive or its denominator is zero; b in T8, if ȳ(200–400 s after peak) − B or peak − B is not positive in any of the 12 files, in which case no file is dropped; and T11, if ȳ − F is not positive in a window of the reference fit or if D = 0. A statistic lost to the 80 % rule (Section 5.4) is treated the same way. A ratio whose denominator is negative is still a number and is evaluated as written (D_r in T3, ρ in T10, R_r and R_c/R_S2 in T2); only a denominator of exactly zero makes it not computable. A test is then passed or failed only if its stated condition holds whatever value the missing statistic could have taken: in T5, two runs with Λ_r < 0.85 are a fail even if the third cannot be computed. Otherwise the test is reported as neither passed nor failed. Alternative not taken: dropping the window or file concerned, which would select data by the quantity under test.

**Other computations of Section 6 (A1.23).** The first text left the following open. None of them changes a statistic; each fixes how it is computed.

- t_d (Section 6.1). The two windows of a pair are neighbours on the 300 s grid and both are kept; a pair with a skipped window in it or between its members is not a pair. Both centres satisfy the condition on t. The midpoint is the edge the two windows share. Of two equal differences the earlier counts.
- Probe samples in an interval (T3, T4). The raw samples are used, not values on the bin grid. A sample belongs to an interval if its time lies inside it or within 10⁻⁵ h of one of its ends; the probe times are rounded to 10⁻⁶ h in the files, and t_d falls on a sample time.
- Ω_r (T3). The largest value of 1 − pO2(t₂)/pO2(t₁) over all pairs of samples t₁ < t₂ in the interval, or 0 if none is positive. This is the literal "largest fractional fall". Alternative not taken: the fall from the first sample to the last. The reading taken gives the larger Ω, which works against a pass of T3.
- t_pH (T4). The 15-min running mean at a sample is the mean of that sample and its two neighbours. The slope at a sample is the difference of the running means 15 min later and 15 min earlier, divided by 0.5 h. The increase of the slope is taken between consecutive samples, and t_pH is the midpoint of the pair of samples with the largest increase, among pairs whose two sample times lie in [t_d − 2 h, t_d + 2 h] and for which both slopes can be formed from the file. The samples that enter a slope may lie up to 20 min outside the interval. This follows the definition of t_d. Of two equal increases the earlier counts. Alternative not taken: a centred second difference assigned to a sample time. The effect on T4 is known. t_d is an edge of the 300 s grid and so falls on a probe sample time, and t_pH lies midway between two samples, so |t_pH − t_d| can only be 2.5, 7.5, 12.5, 17.5 min and so on. The pass condition (≤ 0.25 h) is then met only up to 12.5 min, and the fail condition (> 0.5 h) from 32.5 min. Under the alternative the possible values are 0, 5, 10, 15 min and so on: 15 min would pass, and a fail would begin at 35 min. The reading taken makes a pass of T4 slightly harder and a fail slightly easier.
- Fenton files (Section 6.1, T6–T8). The jump bin j is sought from the first row. The median of the first 20 bins follows the convention of Section 5.4. "The 10 bins before the jump" are rows j − 10 to j − 1. "The 60 s after the injection jump" are the 60 rows j to j + 59: the jump bin is above the baseline by its definition and is the first bin of the response. The peak bin is the largest of rows j to j + 15, the earliest of them if several are equal; this takes in every bin that any reading of "within 15 s after the jump" takes in. In T8, "peak" is the count of the peak bin, and ȳ(200–400 s after peak) is the mean over the rows with t = 200 to 400 s in the row times of T7, and b is the unweighted least-squares slope across the 12 files. In T7 the median of p over the 12 files follows the convention of Section 5.4 as well: it is the seventh smallest value. That value is never below the mean of the two middle values, so the reading taken moves T7 slightly toward its fail condition (median p ≥ 1.7). Alternatives not taken: sums and the peak search that begin at row j + 1; the mean of the two middle values as the median.
- T11. The reference is the unweighted least-squares line through ln(ȳ − F) against the window centre, on the grid windows with centres in [t_inj − 2 h, t_inj], carried forward as F plus its exponential, so that the reference stands for ȳ itself and not for the net rate. E and D compare ȳ with that reference. They are sums over the kept grid windows with centres after t_inj and up to t_d, each term multiplied by 300 s. A skipped window adds to neither. The windows lost to the injection gap would have added to D, so the reading taken can only raise E/D, which works against a pass of T11. Alternative not taken: T11 not computable when a window is skipped, under which it could never be computed, since the gap always skips one.
- T13. The last hour of a file is its last 3600 rows.

## 5. Detector model

### 5.1 Counting

Counts in a 1 s bin are Poisson with mean C_r(t)·(1 s). The spec-coder's Fano factors (medians 1.03–1.12) support this at the 1 s scale (supported; first-difference estimate, not a fit). Linearity of the counter at the highest rates in the dataset (about 1.5×10⁴ cps in the Fenton files) is assumed (unsupported: the paper gives no dead-time figure).

### 5.2 Dark counts and medium background

The dataset contains no dark-count file. Dark rates of 13–15 cps are reported for the same module type in other setups (review C47), which is not evidence for this one. The medium-only trace ends near 91 cps, so most of the floor is either steady medium emission or residual transient. Only F = D + b_∞ enters the model. F is assumed the same for S2 and all bioreactor runs: same detector, vessel, medium and temperature (speculative; day-to-day drift of the dark rate is not excluded). Test T13 checks one consequence.

The flask (S3, about 45 cps at the start) and the Petri dish (Fenton files, 63–797 cps before injection) have different geometry and background. No amplitude is compared across vessels.

### 5.3 Spectral window

The module covers 300–650 nm (review C50). Of the accepted emitters (review C02), triplet carbonyls (350–550 nm) lie inside the window, the 634 nm dimol band of singlet oxygen at its edge, and the 703 nm and 1270 nm bands outside. With η(λ) the detection efficiency and I_j(λ) the spectrum of emitter j,

```
G_r = Σ_j ∫ η(λ)·I_j(λ) dλ
```

and only this sum is observable. If the mix of emitters changes at the metabolic switch, 1 − c_μ mixes a change of yield with a change of spectral overlap. The dataset cannot separate them. Absorption and scattering by the culture itself (turbidity rises with N) are part of the neglected N² term.

### 5.4 Exclusions, fixed now

- Contiguous blocks of 10 or more 1 s bins with exactly zero counts (detector off; this is how the ascorbate injections appear) and the 60 s after each.
- Single 1 s bins more than 8 Poisson standard deviations above the median of the surrounding 300 s. (A1.14) In full: bin j is removed if y_j > m_j + 8·√m_j, where m_j is the median of the 300 bins j − 150 to j + 149, cut off at the ends of the file. The window includes bin j itself, bins with zero counts and bins that another rule removes. Of n sorted values the median is the one at position ⌊n/2⌋ counting from 0, which for even n is the upper of the two middle values. Under this rule the structural check found 0 such bins in runs a, b and c, 1 in each ascorbate run, 5 in S2 and 0 in S3. The first text of this bullet quoted other counts ("3–17 per run, 139 in the 0.1 mM run"). The rule governs, and those counts are withdrawn as an erratum (Section 12).
- The first 0.5 h (rows 0 to 1799, A1.3) of every file recorded in the bioreactor vessel, S2 included (temperature settling).
- A 300 s or 1 h window is used only if at least 80 % of its seconds survive these exclusions; otherwise it is skipped. (A1.15) "Its seconds" are the nominal 300 or 3600. Seconds past the end of the file count as not surviving, so a last, partial window is used only if its surviving seconds still reach 80 % of the nominal length.

**Where each rule applies (A1.16).** Each rule is evaluated on the raw 1 s series of the whole file, independently of the others, and a second is removed if any rule removes it. The zero-block rule and the spike rule apply to every file in 1 s bins other than the Fenton files: runs a, b and c, both ascorbate files, S2 and S3. The 0.5 h rule applies to the bioreactor files (runs a, b and c, both ascorbate files, S2) and not to S3, which was recorded in a flask. No rule of this section applies to the Fenton files. The injection peak on which tests T6–T8 are defined is a short excursion far above its local median, and the spike rule would remove it. `Fig4/4b/a_bioreactor_yeast-wt-YPD.csv`, the copy of run c, enters no fit and no test.

**Windows (A1.15).** The 1 h bins of Section 4.3 are aligned to the file start, and so are the consecutive 300 s windows of Section 6.1: window i covers i·300 s to (i + 1)·300 s. Wherever Section 6 takes a largest value, a slope, a fit or an integral of ȳ over an interval, it uses these consecutive windows, namely those whose centres lie in the interval; this is the grid on which Section 6.1 defines t_d. Where Section 6 names a single time, as in ȳ_r(0.55 h) or ȳ_r(t_d + 0.5 h), the window is the 300 s centred on that time, from t − 150 s to t + 150 s, as Section 6.1 says, and it is not moved onto the grid. ȳ_r(t₁–t₂) is the mean over the surviving seconds between t₁ and t₂. The 80 % rule applies to every window and every interval mean, counted against its nominal length: to a 300 s window centred on a named time, because the rule above names every 300 s window, and to an interval of any other length, because one rule for all then needs no convention per interval. If a window or interval that a statistic names fails the rule, no neighbouring window is put in its place; the statistic is reported as not computable, and the test is judged as Section 4.5 says (A1.21). A window that fails inside a scan is skipped, as the rule above says. With the tallies of Section A this cannot happen to an interval of 0.5 h or longer, since no file loses more than 346 s after its first 0.5 h, and it could happen to a 300 s window only if the window overlapped an injection gap, which no window named in Section 6 does. Alternative not taken: no threshold for intervals other than 300 s and 1 h. The value of any window or bin is the mean over its surviving seconds, and its time is its nominal centre. Alternative not taken for the scans: a window sliding in 1 s steps, which needs a step convention and is not what the definition of t_d uses.

## 6. Predictions, stated before fitting

### 6.1 Definitions used by the tests

- ȳ_r(t): mean count rate over the 300 s window centred on t, after exclusions (cps). ȳ_r(t₁–t₂): mean over that interval.
- F: the floor fitted on S2. Net rate: ȳ − F.
- t_d,r: the midpoint between the two consecutive 300 s windows with the most negative difference, among windows with t > 6 h. In the ascorbate files only windows with t > t_inj + 0.5 h are considered, so that the injection itself is not picked.
- t_inj: the start of the zero-count block in an ascorbate file.
- P_r: the largest ȳ_r in [t_d,r − 2 h, t_d,r].
- Fenton files: the injection jump is the first 1 s bin whose count exceeds 3 × the median of the first 20 bins plus 20 counts (the spec-coder's rule; it gives s = 29–155 and leaves at least 10 s before and 60 s after in every file). The peak bin is the largest bin within 15 s after the jump. B is the mean of the 10 bins before the jump.
- Blindness tags: **blind** (outcome not seen by the theorist in any form); **figure-level** (the published three-run mean or a published statement suggests the outcome); **seen** (numbers bearing directly on the outcome are listed in Section A).

An "inconclusive" band lies between pass and fail wherever both are given.

### 6.2 Tests

| ID | Statement and statistic | File(s) | Pass | Fail | Blindness |
|---|---|---|---|---|---|
| T1 | The medium transient is not a single exponential. Fit (i) F + A·e^(−t/τ) and (ii) Eq. 1 with S = 0 to S2, 0.5 h to end, 30 logarithmic time bins, weights with s = 0.02. | S2 | χ²/dof > 2 for (i) and ≤ 2 for (ii) | χ²/dof ≤ 2 for (i), or > 2 for (ii) | seen (window means) |
| T2 | The transient has the same shape at eightfold amplitude. R_r = [ȳ_r(0.55 h) − ȳ_r(2.5 h)] / [ȳ_r(1.25 h) − ȳ_r(2.5 h)]. Linear store with common history: R_c = R_S2. (Logarithmic decay gives 2.2, a 1/t decay 3.5.) | S2, run c; runs a and b reported only, because their transient is no larger than the cell signal by 2.5 h | 0.67 ≤ R_c/R_S2 ≤ 1.5 | ratio < 0.5 or > 2 | blind |
| T3 | Density and first-order oxygen cannot produce the drop. D_r = 1 − [ȳ_r(t_d + 0.5 h) − F] / [ȳ_r(t_d − 0.25 h) − F]; Ω_r = largest fractional fall of pO2_r between t_d − 0.25 h and t_d + 0.5 h (0 if it rises). With non-decreasing u and no growth coupling, L0 with an oxygen factor o^β, 0 ≤ β ≤ 2, allows D ≤ 1 − (1 − Ω)² ≤ 2Ω. The lower limit β ≥ 0 is the mechanistic range of Section 2.1; a negative β, for which a rise in pO₂ lowers emission, is outside this bound. | runs b, c | D_r > 0.5 and Ω_r < 0.1 in both runs (density with oxygen is then rejected, as predicted) | D_r ≤ 2Ω_r + 0.1 in either run | figure-level; formalises the paper's remark that oxygen was still present. Caveat: Ω assumes the probe zero is right; in run b (reading 13–57) an offset of a few units changes Ω materially. |
| T4 | Growth arrest marks the drop. t_pH,r = the time in [t_d − 2 h, t_d + 2 h] at which the slope of pH (centred difference over ±15 min of the 15-min running mean) increases fastest. | runs b, c (photon and probe files) | \|t_pH,r − t_d,r\| ≤ 0.25 h in both | > 0.5 h in either | figure-level for the mean curve; blind per run |
| T5 | Cell-number scaling of spontaneous emission. λ_r = least-squares slope of ln[ȳ_r − F − Â_r·ℓ] against t over [t_d − 3 h, t_d − 0.5 h], with Â_r fitted on 0.5–2 h. Λ_r = λ_r·t_d,r / ln(N_max/N₀), ln 240 = 5.48. Emission linear in N, constant per-cell emission and exponential growth from N₀ with any lag require Λ ≥ 1. | runs a, b, c; S4 for N_max | Λ_r ≥ 0.85 in all three. The margin covers a factor 2 in N_max (0.13) but not also an offset between file time and inoculation: 1 h moves Λ by about 8 %. | Λ_r < 0.85 in two or more | figure-level. The theorist's reading of Fig. 4a gives roughly 0.3 h⁻¹ × 13 h / 5.48 ≈ 0.7, so **a fail is expected**; see below. |
| T6 | Cell-number scaling of Fenton-induced emission. Σ_k = counts summed over the 60 s after the injection jump minus 60 × the mean of the 10 s before it; group means over the three files. q = log₁₀{[Σ(10⁸) − Σ(0)] / [Σ(10⁷) − Σ(0)]}. | Fenton files a–i (jump as defined in 6.1) | 0.7 ≤ q ≤ 1.3 (linear response between 10⁷ and 10⁸ cells mL⁻¹) | q < 0.5 or q > 1.5 | blind as to q; the paper states only that the signal rises up to 10⁸ and falls at 10⁹ |
| T7 | Time since perturbation. Fit B + A·(1 + t/t_s)^(−p) to each file, 1–400 s after the peak bin (file "l" has only 434 s after its peak), 25 logarithmic bins, s = 0.05. Also fit B + A·e^(−t/τ). | Fenton files a–l | p ≤ 1.3 in at least 10 of 12 files, and the exponential has χ²/dof > 2 in at least 10 | median p ≥ 1.7 (recombination-limited), or the exponential is acceptable in more than 2 files | seen for the first 30 s of file a; blind otherwise |
| T8 | Amplitude scaling of the late level. Across the 12 files, slope b of ln[ȳ(200–400 s after peak) − B] against ln[peak − B]. A linear store gives b = 1; recombination-limited decay gives b = 0. | Fenton files a–l | 0.6 ≤ b ≤ 1.4 | b < 0.4 | blind. Caveat: amplitude varies mainly through cell number, which also changes the chemistry. |
| T9 | Ladder outcome under the rule of Section 4.3. Predicted: (i) L1, growth coupling, earns its place; (ii) ĉ_μ from run a exceeds 0.8; (iii) L2, oxygen, does not earn its place; (iv) β̂ from the L2 fit on run a (with growth coupling present) lies in [0, 2]. | runs b, c scored; run a calibrates | each of (i)–(iv) as stated | the opposite of each. If (i) fails, the growth-coupling hypothesis does not transfer between runs. | (i) and (ii) figure-level; (iii) and (iv) blind. **(iii) has low power**: it can fail only if β is about 1 or more (Section 4.3), so a pass says little. |
| T10 | Bound on a cell-side store. ρ = [ȳ(t_inj + 0.5 h to t_inj + 1 h) − F] / [ȳ(t_inj − 0.5 h to t_inj) − F]. If 1 mM ascorbate removes the source and not the store, ρ is the share of net emission still being released 0.5–1 h after the source stops. Predicted: no large store. | 1 mM ascorbate file | ρ ≤ 0.10 | ρ > 0.20: a store, or an unquenched source, holds a fifth or more of the signal and Eq. 5 is needed | figure-level: Fig. 4b suggests ρ of a few per cent, so a pass is expected. A light leak at injection would raise ρ, so it cannot produce a false pass. |
| T11 | No overshoot after a small antioxidant dose. Reference: straight-line fit to ln(ȳ − F) over [t_inj − 2 h, t_inj], extrapolated. E = time-integral of (ȳ − reference) where positive, D = integral of (reference − ȳ) where positive, both from t_inj to the run's own t_d. Eq. 9 destroys intermediates, so E ≈ 0. | 0.1 mM ascorbate file | E/D ≤ 0.1 | E/D > 0.3: scavenging alone is not enough; something accumulates or ascorbate acts as a pro-oxidant | figure-level: the 0.1 mM trace peaks above the control trace, but run-to-run peaks differ by 30 %, so the outcome is open |
| T12 | Restoring the growth-limiting resource restores emission. The file carries no marker of the glucose addition, so the statistic is computed twice, with t_g = 16 h (Methods) and t_g = 17 h (supplement). | S3 | max of ȳ over [t_g, t_g + 3 h] ≥ 1.5 × ȳ(t_g − 1 h to t_g) for both values of t_g | ratio < 1.2 for both | the paper reports "a temporary increase"; the spec-coder's scan found no step above about 17 cps on a base near 45 cps, so **a fail or an inconclusive result is likely**. Caveat: the supplement says the measurement was interrupted several times for cell counts and the file shows no gaps, so its time axis may be spliced. |
| T13 | One floor for all bioreactor files. | runs a, b, c, both ascorbate files | the mean over the last hour of each file is ≥ 0.9·F | below 0.8·F in any file | seen: last-hour levels are 94–131 cps against about 91 cps at the end of S2 |

Notes on what the tests can and cannot show:

- **T5.** If Λ < 0.85, emission grows more slowly than the cell number must. The readings are: per-cell emission falls during growth (oxygen, or the N² term through turbidity); or growth slows well before arrest (κ not small), in which case L1 with c_μ near 1 predicts exactly this, because emission then follows the growth rate; or N_max of the photon runs is far below that of S4. T5 cannot choose between them. It is kept because the linear-density, constant-per-cell reading is the baseline, and the baseline should be seen to fail if it does.
- **Oxygen scaling.** The dataset has no oxygen manipulation. The only oxygen test is rung L2 (T9 iii, iv), which detects only β of about 1 or more, and oxygen is partly set by the cells. The raw correlations in Section A (0.43–0.74) are not evidence of an oxygen effect: both series share slow trends.
- **Antioxidant dose scaling.** Not testable. With net rates before and after of about 1207→282 cps (0.1 mM) and 1422→123 cps (1 mM), taking a floor of 100 cps, pure competitive scavenging (Eq. 9 with no other component) would need the suppression odds 1/ρ − 1 to scale with dose, a factor 10; the numbers give about 3.3 against 10.6, a factor 3.2. So Eq. 9 alone is already contradicted by numbers seen, and adding an unquenched fraction leaves two unknowns for two doses. T10 and T11 test other consequences.
- **Time since perturbation** is tested three ways: T1 and T2 (light), T7 and T8 (Fenton), T10 (antioxidant).

## 7. Identifiability

| Quantity | Constrained by this dataset? | Why |
|---|---|---|
| F | yes, as a sum | S2. D and b_∞ are not separable: no dark file. |
| T_e, t₀ | weakly | S2 spans 2.3 decades after the first 300 s; the floor trades against T_e. |
| Kernel family (flat barrier spread against two stores) | **no** | Spec-coder's synthetic S2 (30 logarithmic bins, free offset): a single exponential is rejected in every case (χ² 72–3400 at about 26 dof); a power law, a stretched exponential and two exponentials differ by Δχ² of about 4 at a 2 % floor and are separable only below about 1 %. |
| A_r, G_r, t_½,r | yes, per run | |
| Absolute per-cell emission | no | G_r lumps yield, spectral overlap, geometry and N_max; N(t) was not measured. |
| μ₀ | only jointly with the density exponent | The rise rate of emission is (exponent) × μ₀. S4 bounds it loosely (T5): the growth factor is 240 from Sheet2 and 160 within Sheet1. |
| κ | partly | It sets the curvature before the drop and the width of the drop; a store, if present, would also widen the drop. |
| c_μ | yes for 1 − c_μ as the ratio of post-drop to pre-drop net level, if the store is negligible (T10) | Recovered as 0.90 for a truth of 0.90 in the spec-coder's synthetic study. It trades against any error in F. |
| β | only if about 1 or more | Synthetic study: β = 0.3 never detected, β = 1.0 detected in half the replicates at 5 % systematics. Tested without growth coupling, a spurious β of 1.5–1.7 imitates the drop. Collinear with growth in run b (0.9). The probe gain differs between runs and its zero is assumed. Oxygen is consumed by the cells, so the reading is partly an effect of the state the model is trying to explain. |
| f_s, k_min | **no** | Synthetic study: store shares of 0.3 and 0.6 were never detected. The post-drop tail trades against 1 − c_μ and against the oxygen factor o^β. T10 gives a bound, not an estimate. |
| a_h, χ | no | Two doses, one run each, no probes, injection about 1 h before the drop, detector off for 3–5 min at injection and the enclosure possibly opened. |
| Coefficient of the N² term | no | Degenerate with the shape of the latent growth curve. |
| Identity of the limiting resource | no | S4 (Sheet2) shows 46 mM glucose remaining when the count plateaus, which sits awkwardly with glucose exhaustion; S4 is unpaired and scattered, and its two sheets disagree by 2.2 h on when the plateau starts. T12 tests glucose re-supply in a different vessel, with an unmarked addition time. |
| Spectrum, emitter identity | no | One broadband channel. |
| Temperature dependence | no | Constant 30 °C after 0.5 h. |
| Proton-motive force, ATP demand | no | Section 8. |

## 8. Extension: proton-motive force and ATP demand

Not part of the ladder. Everything in this section is speculative and **untestable with the current data**: no study or open dataset was found that pairs intact-cell emission with uncouplers or ATP-synthase inhibitors (review C36, C54).

The extension adds two slow variables for respiring cells, p = Δp/Δp_ref (proton-motive force relative to a reference state) and j = J_ATP/J_ATP,ref (ATP turnover), and replaces the arrested-cell share of Eq. 2:

```
(1 − c_μ)  →  (1 − c_μ)·[ 1 + c_p·(p − 1) ]            first order in the deviation of p
p = p(j, leak)                                          from an upstream respiration model, not from this dataset
```

| Symbol | Meaning | Units | Label | Source |
|---|---|---|---|---|
| p | relative proton-motive force | – | – | upstream model output |
| c_p | ∂ln(respiratory emission)/∂ln p | – | speculative; sign taken as positive | In a model of rat-heart mitochondria, "As the ΔΨ is increased, the steady-state rate of free radical production increases" [Bazil2016]; this is isolated mammalian mitochondria and radicals, not yeast and not photons (C66). |
| j | relative ATP turnover | – | – | upstream model input |

Predictions it would make, for respiring (post-shift) yeast:

| Intervention | Effect on p | Predicted change of net emission | Condition |
|---|---|---|---|
| Uncoupler (for example FCCP), sub-toxic titration | falls ([Bazil2016] simulate uncoupling as increased proton leak, with membrane potential decreasing) | falls monotonically with dose, by c_p·(1 − p) to first order | c_p > 0 |
| ATP-synthase inhibitor (for example oligomycin) | rises (no dissipation through the synthase) | rises by c_p·(p − 1) | c_p > 0; this step has no citation-level support beyond the definition of the inhibitor |
| Either, in exponentially growing, fermenting yeast | – | change no larger than the share 1 − c_μ of the signal, apart from any effect on growth itself | follows from Eq. 2 if growth-coupled emission is non-mitochondrial, as [Vahalova2021] suggest |

The opposite signs for the two interventions are the scaling test: a single slow variable p must account for both. If uncoupler and inhibitor move emission in the same direction, the proton-motive force is the wrong variable. Dose, timing and toxicity thresholds would have to be fixed in a later specification before any such data are opened.

## 9. Implementation outline (Rust)

Outline only; no code is part of this change. One binary crate, no parallel abstractions:

1. **Readers.** (A1.17) One function, parameterised by the delimiter, reads the four dialects (";" with decimal comma; "," with decimal point; tab-separated, for S3; one row per series, for the Fenton files) and returns plain vectors. The first text outlined three functions and did not list the tab-separated file. One function applies the exclusions of Section 5.4 and bins to 300 s or 3600 s.
2. **Model.** One parameter struct holding the four shape parameters (μ₀, κ, c_μ, β), with a rung selector that pins unused parameters to their null values, plus a per-run struct for A, G, t_½. One function returns C_r(t) on the bin grid: the growth curve from the closed form of Eq. 3 by bisection, the transient from Eq. 6, the source from Eq. 2. The store of Eq. 5 is not implemented.
3. **Objective.** Weighted χ² with the variance of Section 4.3.
4. **Minimiser.** A derivative-free simplex search over at most seven parameters, restarted from three starting points, written once and used for calibration and for the three-nuisance held-out fits. (A1.13) The starting points are fixed. The shape start is the same in all three: μ₀ = 0.5 h⁻¹, κ = 1, and c_μ = 0.5 and β = 0.5 where they are free. The nuisance starts are A = first bin − F and G = largest bin − F, each set to 0 if negative, with t_½ at 25, 50 and 75 % of the way from the first bin centre to the last. These are settings of the search, not estimates. The fit reported is the one with the lowest χ² of the three. For a fit that the repository does not yet contain (the S2 calibration and the fits of T1 and T7, Section 4.5), the starting points are committed with the code before that code is run on any dataset file, and are listed in the pull request. No starting point is added or changed after a real-data fit has been seen, except by a further amendment.
5. **Driver.** Calibrate on S2, then on run a per rung; score runs b and c; compute the statistics of T1–T8 and T10–T13; write one table of test outcomes and one of rung scores, with the band of Section 2.4.
6. **Checks before real data.** Recover known parameters from synthetic series generated by the same function with Poisson noise and a correlated 5 % systematic, as in the spec-coder's scratch study. (A1.12) In the check as merged, F, T_e and t₀ are held at the synthetic truth and the oxygen series is synthetic (Section 4.3).

## 10. What this specification does not claim

- It does not claim that the model is correct or that any coefficient has a mechanistic meaning beyond its definition. The reaction scheme in Section 2.1 is an illustration.
- It reports no fit, no estimate and no result. Every number in Section 6 is a threshold chosen in advance, and Section A lists what was already known when it was chosen. Several tests are not blind; one (T5) is expected to fail and one (T12) is likely to.
- It makes no claim about absolute photon yields, emitter identity or spectra.
- It does not claim that a broad distribution of barriers exists in the medium or in cells. The dataset cannot separate it from two discrete stores.
- It does not claim that glucose is the resource whose exhaustion causes the drop.
- It does not claim that oxygen modulates emission in these runs, or that the probe reading is an independent input.
- It does not claim that any coefficient transfers to other cell types.
- It makes no claim about signalling, coherence or diagnostic use. "Effective theory" means separation of time scales. The detector analogy is a source of functional forms and of the practice of scaling tests, not a claim that the physics is shared.
- The extension in Section 8 is not supported by any emission data.

## 11. Open points for review

Settled in review of the first draft: every statistic in Section 6.2 was checked for computability against window positions and file structure (which led to the changes in the definitions of t_d, the Fenton jump, and the windows of T2, T7 and T12); the scoring rule was simulated (which reversed the order of the oxygen and growth-coupling rungs and removed the store from the ladder).

Still open:

- The supplementary PDF of [Vahalova2021] was read by the spec-coder, not by the theorist.
- The synthetic studies used one set of true parameters and 8–16 replicates per case. They show that the rule behaves sensibly there, not that it does everywhere.
- Which time axis of S4 is right, and how file time relates to inoculation time.
- (A1.9) The model is compared with 1 h-bin means at the bin centre. In the bin that holds the drop the rate changes several-fold within the hour, so the mean over the bin and the value at its centre differ. κ and t_½ can take up part of that difference. Whether they take up all of it has not been checked on synthetic series averaged from a finer grid; the recovery check generates and fits at the same bin centres and so cannot show it. κ̂ describes the drop as seen through 1 h bins and is not to be read as the sharpness of arrest.
- (A1.12) The effect of an error in the S2 calibration on the rung outcomes has not been simulated.
- (A1.14) The definition behind the spike counts of the first text is not known.

## 12. Amendment log

### Amendment 1, 2026-12-02

**State of knowledge.** When this amendment was written, no model had been fitted to any file of the dataset and no statistic of Section 6 had been computed. The only output from the dataset since the first text is the structural table now in Section A. The author of the amendment (spec-theorist) did not open the dataset, did not run the `check` command, and tried no alternative spike definition against the data. The statement about what others did rests on the bodies of PR #3 and PR #4 and on the task statement for this amendment.

**Why.** Two implementation sessions (PR #3, model core; PR #4, readers) found points the first text does not settle, and one place where it disagrees with itself: the spike counts quoted in Section 5.4. Each session took the smallest reading and listed its questions. This amendment rules on those questions, so that the session that writes the driver has no reading left to choose.

**How a reading was chosen.** The rules are applied in this order.

- R1. Where the text of the specification settles the point, the text stands. A number that the text relays as a description does not override a rule that the text states.
- R2. Where the text leaves the point open and the merged code took a reading without having seen any count value or statistic from the dataset, that reading stands. PR #3 read no dataset file; the only output of PR #4 from the dataset is the structural table. Such a reading was fixed blind, and the synthetic recovery results are known only for it.
- R3. Otherwise, the reading that needs no further convention or parameter.
- R4. No reading was chosen for its expected effect on a prediction of Section 6. Where the direction of an effect on a test is known, the body text states it (A1.6, A1.19, A1.23).

**Section 6.** No threshold, statistic or file assignment of Section 6 is changed, and the text of Section 6 is unchanged. These rulings, made elsewhere, fix how its statistics are computed: which fit supplies F (A1.12), which fits decide T9 (iii) and supply β̂ for T9 (iv) if L1 fails (A1.7: T9 (iii) names "L2", and is then decided by β freed on top of L0), where the 300 s windows lie (A1.15), that the exclusions of Section 5.4 do not apply to the Fenton files (A1.16), how the logarithmic bins of T1 and T7 are built and fitted (A1.18), how Â_r and λ_r of T5 are computed (A1.19), what is reported when a statistic cannot be evaluated (A1.21), the details of t_d, Ω, t_pH, the Fenton rows, T11 and T13 (A1.23), and which fit supplies ĉ_μ for T9 (ii) (A1.24). Two of them meet a test that could not be computed as the first text stood. Section 5.4 named no files, and its spike rule, applied to a Fenton file, would remove the injection peak on which T6–T8 are defined. And the 25 logarithmic bins of T7 cannot all hold a 1 s row: two are empty in every file, so χ²/dof is formed from 23 bins.

| # | Point | Ruling | Chosen by | Alternative recorded | In the body |
|---|---|---|---|---|---|
| A1.1 | Status line and reading notes | Say that code now exists, what it has been run on, and how amended text is marked. | fact | – | Status; "How to read" |
| A1.2 | Which Zenodo record (PR #4, question 8) | The cited DOI is the concept DOI. The files are those of version 10.5281/zenodo.4382343, tied to the SHA-256 values in data/README.md. | fact, as recorded in PR #4 and data/README.md | – | "How to read" |
| A1.3 | Common time origin of probe and photon files (PR #4, question 3) | The probe time column is used as it stands and shares its zero with the photon file. Row k of a photon file covers k s to k + 1 s. Labelled an unsupported assumption. | R2, R3: no offset parameter | an offset between the clocks; none is known | "How to read"; Section 5.4 |
| A1.4 | Prior exposure | The structural table of PR #4 and the spike counts under the rule are added. | task | – | Section A |
| A1.5 | Fit domain (PR #3, question 3; the bounds the code introduced) | μ₀ > 0, κ ≥ 0, 0 ≤ c_μ ≤ 1, A_r ≥ 0, G_r ≥ 0; for S2 also F ≥ 0, T_e > 0, t₀ ≥ 0; β unbounded; C finite and positive. A value on a bound is reported as such. | R1: each bound follows from a definition (share, count rate, duration, delay, φ in [0, 1]); β is left free so that T9 (iv) can fail. R2 for the bounds as coded. | c_μ, A_r and G_r free in sign | Section 2.3 |
| A1.6 | Oxygen reference and gridding (PR #3, question 9; PR #4, questions 2 and 4) | Reference: mean of raw samples with 1 h ≤ t ≤ 2 h, ends included. Grid: linear interpolation at bin centres. In the synthetic generator the reference is the value of the one bin from 1 to 2 h. | R1 for the reference; R2 and R3 for the gridding | mean of the samples inside each bin. The reading taken rests on one probe sample per 1 h bin, which can weaken rung L2. | Sections 2.3, 4.3 |
| A1.7 | The ladder if L1 fails (PR #3, question 5) | β is freed on top of L0 with c_μ = 0 ("L0+β"), and that decides T9 (iii). T9 (iv) always takes β̂ from the run-a fit with c_μ and β both free. | R1: Section 4.1 ("returned to the null value before the next rung is tested"), Section 4.3, and the words of T9 (iv) | not testing oxygen once L1 has failed; this would decide T9 (iii) by construction. In Section 4.1, "excluded combination" describes the order of the ladder and is not a ban on this fit. | Section 4.1 |
| A1.8 | C_i in the variance (PR #3, question 1) | The model rate. | R1: C is the model's expected count rate in Eq. 1 | the observed bin mean | Section 4.3 |
| A1.9 | Where the model is evaluated in a bin (PR #3, question 7) | At the nominal bin centre, in the generator and in every fit on 1 h bins. Not averaged over the bin. | R2. R3 does not separate the two readings and is not what decides here. | the mean of the model over the surviving seconds of the bin, which is the reading taken for the logarithmic bins of T1 and T7, where no code existed (A1.18). Cost of the reading taken: an unchecked misfit in the bin that holds the drop (Section 11). | Sections 4.3, 11 |
| A1.10 | "Falls in each of the two runs" (PR #3, question 4) | Strictly lower χ² in run b and in run c; the summed fall is at least 9, 9 included. | R1 | a minimum fall per run, which needs a further threshold | Section 4.3 |
| A1.11 | The systematic in the generator (PR #3, questions 8 and 11) | It multiplies the rate before the Poisson draw. Its 5 % and its correlation e⁻¹ apply at the level of the 1 h bin. | R1: Section 4.3 defines s per 1 h bin and gives the variance as shot noise plus (s·C)². R2. | multiplying the drawn count; a continuous process averaged over bins (about 4.3 % and 0.54) | Section 4.3 |
| A1.12 | F, T_e, t₀ and oxygen in the recovery check (PR #3, questions 2 and 6); the S2 calibration fit | In the check, F, T_e and t₀ stay at the synthetic truth and the oxygen series stays synthetic. On real data the S2 calibration is the fit of Section 4.3 on 1 h bins from 1 h at s = 0.05; it supplies F, T_e, t₀ and the RMS that can raise s. | R2 for the check; new synthetic studies are outside this amendment. For the calibration, the text does not settle the point. For the reading taken: Section 4.2 refers the calibration to Section 4.3, which speaks of "the 1 h-bin residuals of S2 about its fitted Eq. 1". Against it: Section 3.2 says "Fits therefore start at t = 0.5 h", directly under the table that has T_e and t₀ fitted on S2. That sentence is read as a lower bound, the same one as the 0.5 h exclusion of Section 5.4, and not as the start of the calibration grid, because it stands beside the "1 h bins from t = 1 h" of Section 4.3, on which A_r is fitted in every run. It still supports the alternative, whose fit does begin at 0.5 h. R3 then decides: calibration and ladder fits share one grid, one weighting and one way of evaluating the model, where the alternative mixes two. | rerunning the check with the real probe shapes; taking F, T_e and t₀ from fit (ii) of T1 (30 logarithmic bins from 0.5 h, s = 0.02). That fit is fully specified since A1.18, begins at 0.5 h as Section 3.2 says, and uses the half hour in which the transient is steepest. The direction of the effect on the tests that use F is not known. | Sections 3.2, 4.3, 9, 11 |
| A1.13 | Starting points (PR #3, question 10) | Fixed as in the merged code. For fits not yet written, committed before the code is run on a dataset file. None changed after a real-data fit is seen. | R2 | – | Section 9, item 4 |
| A1.14 | Spike rule against spike counts (PR #4, question 1) | The rule text governs. Its open details are fixed as the merged code has them: window j − 150 to j + 149, cut at the file ends, bin j and zero bins included, upper median, raw series. The counts "3–17 per run, 139 in the 0.1 mM run" are withdrawn. | R1 for the rule over the counts; R2 for the details (PR #4 states that the rule was fixed before the files were read and not adjusted afterwards) | a symmetric window of 301 bins, a window without bin j, the lower median; none was tried on the data | Sections A, 5.4, 11; erratum below |
| A1.15 | Bin alignment and end of file (PR #4, question 5); windows of Section 6.1 | 1 h bins and consecutive 300 s windows are aligned to the file start. A window that Section 6.1 centres on a named time stays centred there. The 80 % rule counts against the nominal length and applies to every window and interval mean; a named window or interval that fails it makes its statistic not computable (A1.21). | R1: "from t = 1 h", "the 300 s window centred on t", "two consecutive 300 s windows", "at least 80 % of its seconds" of "a 300 s or 1 h window". R2 for the grid as coded. R3 for interval means of other lengths. | a sliding window for the scans; no 80 % threshold for intervals other than 300 s and 1 h | Sections 3.2, 4.3, 5.4 |
| A1.16 | Which exclusion applies to which file (PR #4, question 6) | Zero-block and spike rules: every 1 s file except the Fenton files. 0.5 h rule: bioreactor files, not S3. Fenton files: no exclusion. Rules are evaluated independently on the raw series. | R1 for the 0.5 h rule ("recorded in the bioreactor vessel"); computability of T6–T8 for the Fenton files; R2 | applying the spike rule to the Fenton files, under which T6–T8 cannot be computed | Section 5.4 |
| A1.17 | Number of reader functions (PR #4, question 7) | One function parameterised by the delimiter conforms; S3 is a fourth, tab-separated dialect. | Section 9 is an outline; R2 | three functions | Section 9, item 1 |
| A1.18 | Logarithmic bins of T1 and T7 (scope extension) | Edges equal in ratio between the times the test names. Datum: mean over surviving rows; empty bins dropped. Model: mean over the same rows. Weights of Section 4.3 with the s of the test. B fixed in T7. dof = bins with data − free parameters. In T7, 23 of the 25 bins carry data. | R1 for the edges, for s and for B (Sections 3.4 and 6.1 define B as a measured mean). R3 for the model value (no time has to stand for a bin), for dropping empty bins (the edges stay as registered) and for the domain. No code existed, so R2 does not apply. | model at the geometric or arithmetic bin centre; B free; merging empty bins or moving the edges so that all 25 hold a row | Section 4.5 |
| A1.19 | Â_r and λ_r of T5 (scope extension) | Â_r: unweighted least squares of F + A·ℓ on the 300 s grid windows with centres in 0.5–2 h, A the only free parameter, F, T_e, t₀ from the S2 calibration. λ_r: unweighted slope on the grid windows; not computable if the logarithm has a non-positive argument. | R1: T5 names one fitted quantity and one interval, and calls the slope "least-squares". R3: no cell term, no value of s. | weights of Section 4.3; a joint fit with a cell term; A_r from the ladder fit. The reading taken raises λ_r where cells emit before 2 h, which is the direction of a pass of T5. | Section 4.5 |
| A1.20 | Ascorbate bins "before the injection gap" (scope extension) | The 1 h bins that end at or before t_inj. The bin that holds the injection is left out. No statistic of Section 6 uses this fit. | R1 ("before the injection gap"); R3 (whole bins of the existing grid) | cutting the bin that holds the injection at t_inj | Section 4.2 |
| A1.21 | A statistic that cannot be evaluated: logarithm of a non-positive number, division by zero (T5, T6, T8, T11; second scope extension) | Nothing is dropped, floored or replaced. The statistic is not computable. The test is passed or failed only if its condition holds whatever the missing value; otherwise neither. | R3: no floor value and no selection rule is needed. Dropping would select data by the quantity under test. | dropping the window or file concerned; treating a negative denominator as not computable, which the formulas as written do not require and which would turn a formal fail of T2 into no outcome | Sections 4.5, 5.4 |
| A1.22 | Whether the first real-data run fits Section 4.4 (second scope extension) | It does not, and it does not fit the ascorbate runs at all. T10, T11 and T13 are computed from them. A later fit needs an amendment first and decides no test. | R3: a fit of Eq. 9 needs conventions this document lacks. No test and no reported quantity uses a_h or χ, and Section 7 lists them as not identifiable. | fitting it in the first run as a descriptive result | Section 4.4 |
| A1.23 | Details of t_d, Ω (T3), t_pH (T4), the Fenton rows (T6–T8), T11 and T13 (second scope extension: further points the driver would have had to choose) | As listed in Section 4.5. | R1 where the words decide ("largest fractional fall", "consecutive", "after the jump" for a bin that is by definition above baseline, "last hour"). R3 elsewhere: the median convention of Section 5.4, the pattern of t_d for t_pH, unweighted fits, the earlier of two ties. No code existed. | Ω from first to last sample; a centred second difference for t_pH; Fenton sums and peak search from row j + 1; the mean of the two middle values as the median of p in T7; T11 not computable when a window is skipped. The Ω taken works against a pass of T3, the T11 sums against a pass of T11, and the upper median of p toward a fail of T7. The t_pH taken can only give 2.5, 7.5, 12.5, … min from t_d, where the alternative gives 0, 5, 10, 15, …; against T4's limits of 15 and 30 min this makes a pass slightly harder and a fail slightly easier. | Section 4.5 |
| A1.24 | Open details of Section 4.3 (second scope extension, further points) | Fractional RMS: plain root mean square over the 1 h bins of S2, no correction for fitted parameters; a raised s applies to every cell-run fit. The secondary analyses are run in the first real-data run; the in-sample likelihood ratio is the fall in χ². ĉ_μ of T9 (ii) comes from the L1 fit. The search is the merged one. | R1 ("RMS"; "reported"). R3 for the likelihood ratio (no second objective). R2 for ĉ_μ and the search (as merged). | an RMS corrected for the four fitted parameters, which is larger by a factor √(n/(n − 4)) and raises s sooner; a likelihood ratio with the variance normalisation; ĉ_μ from the fit with β also free | Section 4.3 |
| A1.25 | The band of Section 2.4 (second scope extension, further points) | τ_p = 10 s. Reported at the 1 h bin centres. dσ/dt by the difference between neighbouring bin centres. Decides no test. | R1 for τ_p (the only value given); R3 for the difference on the grid already in use | a derivative on a finer grid | Section 2.4 |

**Erratum (A1.14).** The first text of Section 5.4 said of the spike rule: "the spec-coder counted 3–17 per run, 139 in the 0.1 mM run". The rule as written, implemented before the files were read, removes 0 seconds in each of runs a, b and c, 1 in each ascorbate run, 5 in S2 and 0 in S3. The earlier counts were relayed by the spec-coder, and the definition that produced them is recorded neither in this document nor in the repository. They were a description and not part of the rule, so the rule stands and the counts are withdrawn. The definition behind them is not reconstructed: finding one that reproduces them would mean trying definitions against the data, and would fit the exclusion to the data. No threshold or statistic of Section 6 refers to those counts. Whatever the earlier definition flagged stays in the data, apart from the seconds the rule itself removes.

**Where each listed point is ruled.** PR #3, questions 1 to 11: A1.8, A1.12, A1.5, A1.10, A1.7, A1.12, A1.9, A1.11, A1.6, A1.13, A1.11. PR #4, questions 1 to 8: A1.14, A1.6, A1.3, A1.6, A1.15, A1.16, A1.17, A1.2. Fit domain: A1.5. Spike-count mismatch: A1.14. Section A: A1.4.

**Scope extensions.** A1.18 to A1.20, and then A1.21 to A1.25, were added on the same day at the request of the coordinator, after the entries before them had been reviewed, under the same state of knowledge and the same rules R1 to R4. A1.18 to A1.22 settle points that earlier versions of this amendment had listed as open. A1.23 to A1.25 settle further points at which the driver would otherwise have had to choose, found by reading Sections 2.4, 4.3 and 6 for that purpose. None of them needed knowledge of the data.
