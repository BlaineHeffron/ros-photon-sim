# Model specification: effective emission law for yeast autoluminescence

Status: specification only, written 2026-12-02 before any model on the ladder was fitted to any data. No model code exists yet. The simulator this document specifies is a hypothesis, not evidence.

How to read this document:

- Citation keys in square brackets resolve in [references/references.bib](../references/references.bib). Claim tags such as (C56) point to rows in [evidence/claim-ledger.csv](../evidence/claim-ledger.csv), which give the passage each claim rests on and how much of the source was read. Tags C01–C55 belong to [review/prior-work.md](../review/prior-work.md).
- Every coefficient and assumption carries one of five labels: established, supported, contested, speculative, unsupported. For a fitted coefficient the label describes the evidence that the term exists and has the stated form; its value is "fitted".
- "Dataset" means doi:10.5281/zenodo.4382342 [Vahalova2020data], CC BY 4.0, the raw data of [Vahalova2021]. File paths are relative to the unpacked archive. The files are not copied into this repository.
- All times are **file time**: seconds since the first row of a file, divided by 3600. The published Fig. 4 uses a time axis that differs from file time by about 1 h (spec-coder's comparison of the steepest drop: 12.9–13.3 h in the files, about 12 h in the figure).
- "cps" means counts per second in the detector's 1 s bins.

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
| o_r(t) | oxygen reading relative to the run's own reference | – | unsupported assumption: the probe zero is correct and only the gain is unknown. With the power-law form a gain error only rescales G_r. | probe column 3 divided by its mean over 1–2 h |
| f_s | share of cell emission that passes through a store | – | speculative (Section B.2) | not fitted: not identifiable here (Sections 3.3, 7); 0 on the ladder |
| K_c(τ) | release kernel of the store | s⁻¹ | speculative | Eq. 8; not fitted |
| N_max/N₀ | growth factor, used only in test T5 | – | supported (S4: 4.75×10⁵ → about 1.2×10⁸ cells mL⁻¹, one unpaired run) | taken from S4: 240, uncertain by a factor 2 |
| τ_p | relaxation time of the prompt chain | s | speculative | assumed ≤ 10 s; used only for the band in Section 2.4 |

### 2.4 The neglected order as a model uncertainty

Following [Furnstahl2015], the first omitted term in each small parameter is attached to every prediction of C_r(t) as a band:

```
U_r(t)² = ( τ_p · dσ_r/dt )²  +  ( c̄ · δ_O(t)^(n_O+1) · σ_r(t) )²          (cps²)
```

where n_O is the oxygen order kept (0 in L0 and L1, 1 in L2) and c̄ = max(1, |β̂|) is the assumed natural size of an omitted coefficient (speculative: nothing here guarantees order-one coefficients). The first term is the leading correction to adiabatic following. U_r is reported with every predicted curve and is used to judge whether a misfit is larger than the model's own stated ignorance. It is **not** used as a weight when rungs are compared (Section 4.3), because rungs would then be scored with different error bars.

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
- Whether the signal is light-induced delayed luminescence, autoxidation of the medium, or both is open. [Vahalova2021] suggest "slowly fading auto-oxidation" of YPD for the early oxygen decline. The temperature also settles during the first 0.5 h. Fits therefore start at t = 0.5 h.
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

A rung that fails the rule in Section 4.3 is dropped: its parameter is returned to the null value before the next rung is tested.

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

### 4.3 Scoring and the rule for earning a place

- Data are averaged in 1 h bins from t = 1 h to the end of the file, after the exclusions of Section 5.4.
- Weights: var_i = C_i/Δ_i + (s·C_i)², with Δ_i the live seconds in bin i and s a fractional systematic level, independent between 1 h bins. **s = 0.05, fixed now.** If the 1 h-bin residuals of S2 about its fitted Eq. 1 have a fractional RMS above 0.05, s is raised to that value before any cell run is scored.
- χ²_h(L) is the weighted sum of squared residuals of rung L on held-out run h, with shape parameters frozen from run a and the three nuisances fitted on run h.
- **Rule.** A rung earns its place if χ²_b + χ²_c falls by at least 9 relative to the best rung already accepted, and falls in each of the two runs. The rung under test is added on top of the best accepted rung.
- Secondary, reported but not decisive: the same procedure with run b, then run c, as the calibration run; and the in-sample likelihood ratio on run a.

Why this rule: the spec-coder simulated three runs with Poisson noise times a correlated multiplicative systematic of 2–5 % (correlation time 1 h). With 5-min bins a spurious oxygen term was accepted in 97–100 % of replicates by an in-sample χ² difference test, whatever the weighting. With 1 h bins and the true systematic level as a floor the false-positive rate fell to 12–25 %, and an oxygen modulation of 10 % per standard deviation of pO₂ was detected in 75 % of replicates at 5 % systematics. Shot noise is 0.2–0.6 % per 5-min bin and is not the limit. In-sample comparison therefore cannot tell the rungs apart honestly; frozen-parameter prediction of held-out runs can, coarsely.

The spec-coder then simulated this rule itself, with Eqs. 1–4 as written, the real probe shapes as o_r, growth coupling of 0.9 in the truth, and correlated systematics of 2, 5 and 8 %:

| Truth | L1 (growth coupling) accepted | L2 (oxygen) accepted |
|---|---|---|
| β = 0, systematics 2, 5 or 8 % | 16 of 16 at each level; ĉ_μ = 0.90 | 0 of 16 at each level |
| β = 0.3, systematics 5 % | – | 0 of 16 |
| β = 1.0, systematics 5 % | – | 4 of 8 |

Reading: the rule separates L1 from L0 reliably and does not accept a spurious oxygen term in this order. It detects a real oxygen effect only if β is about 1 or more. A verdict "L2 does not earn its place" therefore means "β is below about 1", not "oxygen has no effect".

How coarse: there are two held-out runs. The rule can show that a rung fails to transfer; it cannot give a significance level.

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
- Single 1 s bins more than 8 Poisson standard deviations above the median of the surrounding 300 s (the spec-coder counted 3–17 per run, 139 in the 0.1 mM run).
- The first 0.5 h of every file recorded in the bioreactor vessel, S2 included (temperature settling).
- A 300 s or 1 h window is used only if at least 80 % of its seconds survive these exclusions; otherwise it is skipped.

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

1. **Readers.** Three functions for the three file dialects (";" with decimal comma; "," with decimal point; one-row-per-series), each returning plain vectors. One function applies the exclusions of Section 5.4 and bins to 300 s or 3600 s.
2. **Model.** One parameter struct holding the four shape parameters (μ₀, κ, c_μ, β), with a rung selector that pins unused parameters to their null values, plus a per-run struct for A, G, t_½. One function returns C_r(t) on the bin grid: the growth curve from the closed form of Eq. 3 by bisection, the transient from Eq. 6, the source from Eq. 2. The store of Eq. 5 is not implemented.
3. **Objective.** Weighted χ² with the variance of Section 4.3.
4. **Minimiser.** A derivative-free simplex search over at most seven parameters, restarted from three starting points, written once and used for calibration and for the three-nuisance held-out fits.
5. **Driver.** Calibrate on S2, then on run a per rung; score runs b and c; compute the statistics of T1–T8 and T10–T13; write one table of test outcomes and one of rung scores, with the band of Section 2.4.
6. **Checks before real data.** Recover known parameters from synthetic series generated by the same function with Poisson noise and a correlated 5 % systematic, as in the spec-coder's scratch study.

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
