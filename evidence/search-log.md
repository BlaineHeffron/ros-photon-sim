# Search log: prior-work review (ros-photon-sim)

Run by the review-author session (claude:57fd0c5c), Cadre room thr_389cdaf2c66d4479b4d14898df7d7de9.

**Dates.** All searches were run on 2026-12-01 local time, which is 2026-12-02 04:28–05:30 UTC.

**Screening.** There was one screener. Records were screened on title, plus the abstract where the source returned one. Records "taken forward" were then checked for open access, retrieved where possible, and read. How much of each was read is recorded in `evidence/claim-ledger.csv` (column read_extent).

**Starting leads.** These came from the three sections dated 2026-12-01 in the coordinator's `biophoton-field/evidence/search-log.md`. Each lead was re-verified here, not copied:

| Lead | Re-verification |
|---|---|
| Crogman et al. 2026 and its code archive | Paper read in full; archive downloaded and read |
| Follow-up archive 10.5281/zenodo.23138979 | Downloaded; README files read |
| Yeast dataset 10.5281/zenodo.4382342 | Downloaded; DataCite record read |
| Vahalová 2021 | Full text read |
| Oros 2018 dataset | Zenodo and DataCite records read |
| Mould 2026 dataset | DataCite record read |

**Tools.**

- `paper-search` `search_papers`, federated (default sources) or restricted to Europe PMC.
- Crossref REST API (`/works/{doi}`, `/works?query.bibliographic=`).
- OpenAlex REST API (`/works/doi:{doi}`) for open-access status, licence, PMCID and repository locations.
- Europe PMC REST API, for abstracts and full-text XML.
- NCBI E-utilities, for PubMed abstracts.
- DataCite REST API and Zenodo REST API, for dataset and software records.

Requests to these services carried a generic client string and no personal details. Institutional-access tools and shadow libraries were not used.

## 1. Keyword searches

"Returned" is the number of records the tool returned. The cap was 15 for federated searches (10 for P21, P22 and P26) and 20 for Europe PMC. These are not total hit counts.

In the Europe PMC rows, `UPE` stands for: `("ultraweak photon emission" OR "ultra-weak photon emission" OR "biological autoluminescence" OR "spontaneous chemiluminescence" OR "low-level chemiluminescence" OR biophoton*)`.

| ID | Source | Query | Returned | Taken forward (citation key) |
|---|---|---|---:|---|
| P01 | paper-search federated | `ultraweak photon emission reactive oxygen species mechanism triplet carbonyl singlet oxygen` | 15 | Pospisil2019; Prasad2018; Crowther2026 (also leads 10.1620/tjem.135.387, 10.1117/1.3616135 not taken) |
| P02 | paper-search federated | `Russell mechanism peroxyl radical termination singlet oxygen chemiluminescence yield` | 15 | Fedorova2006; Romodin2021; Shimizu2025 (10.1016/j.jphotobiol.2014.03.028 closed, dropped) |
| P03 | paper-search federated | `singlet oxygen dimol emission 634 nm 1270 nm biological chemiluminescence` | 13 | Havaux2022; Vahalova2021 |
| P04 | paper-search federated | `lipid hydroperoxide chemiluminescence excited triplet carbonyl quantum yield` | 15 | Mano2014; Cadenas1981brain; Brash2023 (Cilento 1984 dropped: publisher page blocked) |
| P05 | paper-search federated | `dioxetane decomposition triplet excited carbonyl chemiexcitation biological` | 15 | Brash2023 |
| P06 | paper-search federated | `spectral distribution ultra-weak photon emission cells wavelength` | 15 | Mould2024; VanWijk2020 (10.1117/12.2069897 closed, dropped) |
| P07 | paper-search federated | `oxygen dependence spontaneous chemiluminescence organ` | 15 | Boveris1980; Cadenas1981hep (10.1104/pp.76.2.447 dropped: PMC scan only) |
| P08 | paper-search federated | `kinetic chemiluminescence mathematical model lipid peroxidation chain reaction` | 15 | Salvador1995; Naumov2023 |
| P09 | paper-search federated | `Vladimirov chemiluminescence kinetics free radical lipid peroxidation iron` | 15 | Romodin2021; Romodin2022; Sharov1996; Prasad2011; Ivanova2012 (10.1042/bj3520027 dropped: PMC scan only) |
| P10 | paper-search federated | `chemiluminescence Fe2+ induced lipid peroxidation liposomes kinetics fast flash` | 14 | Sharov1996 |
| P11 | paper-search federated | `computational model mitochondrial superoxide production respiratory chain` | 15 | Markevich2015; Selivanov2011; Mazat2019; Chenna2022; Duong2021 |
| P12 | paper-search federated | `kinetic model hydrogen peroxide cytosol peroxiredoxin lifetime` | 15 | Lim2015 |
| P13 | paper-search federated | `ultra-weak photon emission decay kinetics hyperbolic model` | 15 | none new (Piao 2020 a/b considered, dropped as marginal) |
| P14 | paper-search federated | `biological autoluminescence yeast oxygen Fenton` | 15 | Vahalova2021; Bereta2021 |
| P15 | paper-search federated | `ultraweak photon emission antioxidant suppression cells time course` | 15 | none |
| P16 | paper-search federated | `spontaneous photon emission mitochondria inhibitor antimycin rotenone cyanide` | 15 | none (no UPE-with-inhibitor study) |
| P17 | paper-search federated | `ultraweak photon emission uncoupler FCCP DNP` | 3 | none (3 records, none relevant) |
| P18 | paper-search federated | `ultra-weak photon emission oligomycin ATP synthase` | 15 | none |
| P19 | paper-search federated | `ultraweak photon emission medium background dark count photomultiplier` | 13 | Esmaeilpour2020 |
| P20 | paper-search federated | `ultra-weak photon emission mammalian cells photomultiplier cancer cell lines` | 15 | Mould2026; VanWijk2020; Esmaeilpour2020 |
| P21 | paper-search federated | `ultraweak photon emission neutrophils NADPH oxidase PMA` | 10 | Burgos2017; Burgos2017onco; Burgos2017gsh |
| P22 | paper-search federated | `yeast lipid composition polyunsaturated fatty acids absence lipid peroxidation` | 10 | Ali2023 (10.1128/br.39.3.197-231.1975 dropped: PMC scan only) |
| P23 | paper-search federated | `chemiluminescence spectra Chlamydomonas chlorophyll emission ultra-weak` | 15 | Prasad2011; Havaux2022 |
| P24 | paper-search federated | `rate constants superoxide hydroperoxyl radical aqueous solution` | 15 | none (Bielski 1985 JPCRD identified separately; closed, not used) |
| P25 | paper-search federated | `singlet oxygen lifetime water rate constants quenching solution compilation` | 15 | none (Wilkinson 1995 JPCRD closed, not used) |
| E01 | paper-search, Europe PMC only | `UPE AND (antimycin OR rotenone OR cyanide OR myxothiazol)` | 20 | none beyond P-series (records are mitochondria/fluorescence papers; 10.3389/fphys.2023.1268075 is a signalling-claim study, excluded) |
| E02 | paper-search, Europe PMC only | `UPE AND (FCCP OR CCCP OR dinitrophenol OR uncoupler)` | 20 | none |
| E03 | paper-search, Europe PMC only | `UPE AND oligomycin` | 20 | none |
| E04 | paper-search, Europe PMC only | `UPE AND (anoxia OR hypoxia OR "oxygen deprivation" OR nitrogen) AND kinetics` | 20 | Ponya2022 (already seen) |
| E05 | paper-search, Europe PMC only | `UPE AND ("Fenton" OR "hydrogen peroxide") AND cells AND time` | 20 | Sasak2024 |
| E06 | paper-search, Europe PMC only | `UPE AND (ascorbate OR "ascorbic acid" OR "N-acetylcysteine" OR "vitamin E" OR tocopherol OR Trolox)` | 20 | none new |
| E07 | paper-search, Europe PMC only | `UPE AND (dataset OR "raw data" OR zenodo OR figshare) AND oxygen` | 20 | none new |
| E08 | paper-search, Europe PMC only | `UPE AND ("medium" OR "culture medium") AND (background OR "dark count")` | 0 | 0 records |
| E09 | paper-search, Europe PMC only | `UPE AND (spectrum OR spectral) AND ("cut-off filter" OR "cutoff filter" OR "interference filter")` | 20 | Rac2015 |
| E10 | paper-search, Europe PMC only | `chemiluminescence AND "lipid peroxidation" AND ("kinetic model" OR "mathematical model" OR "computer simulation")` | 20 | none |
| E11 | paper-search, Europe PMC only | `(Vladimirov OR Proskurnina OR Izmailov) AND chemiluminescence AND kinetics` | 20 | Vladimirov2011; Romodin2021; Romodin2022 |
| E12 | paper-search, Europe PMC only | `"singlet oxygen" AND "dimol" AND (lipid OR biological)` | 20 | none new |
| P26 | paper-search federated | `Saccharomyces cerevisiae polyunsaturated fatty acids desaturase lipid peroxidation susceptibility` | 10 | OlmosOrizaba2022 |
| E13 (2026-12-02, Europe PMC REST directly) | Europe PMC REST API | `ABSTRACT:(chemiluminescence) AND ABSTRACT:(neutrophil* OR phagocyte* OR leukocyte* OR granulocyte*) AND ABSTRACT:("mathematical model*" OR "kinetic model*" OR "computational model*" OR simulation*)` | 4 (total) | none (off-target; the phrase `"mathematical model*"` does not match "modeling") |
| E14 (2026-12-02, Europe PMC REST directly) | Europe PMC REST API | `ABSTRACT:(chemiluminescence) AND ABSTRACT:(mitochondri* OR hepatocyte* OR yeast OR tissue) AND ABSTRACT:("mathematical model*" OR "kinetic model*") AND ABSTRACT:("reactive oxygen" OR "lipid peroxidation" OR superoxide OR "singlet oxygen")` | 0 (total) | none |
| E15 (2026-12-02, Europe PMC REST directly) | Europe PMC REST API | `TITLE:(chemiluminescence OR "photon emission" OR biophoton*) AND TITLE:(model OR modeling OR modelling OR simulation)` | 111 (total; first 50 screened) | none new (mostly SPECT imaging and analytical chemistry; Ponya2022 already cited; 10.1021/jp404891h is electrochemical luminol, not cells) |
| E16 (2026-12-02, Europe PMC REST directly) | Europe PMC REST API | `ABSTRACT:(chemiluminescence) AND ABSTRACT:(granulocyte* OR neutrophil* OR phagocyte* OR leukocyte*) AND ABSTRACT:("mathematical modeling" OR "mathematical modelling" OR "kinetic modeling" OR "kinetic modelling" OR "mathematical model")` | 1 (total) | Tikhonova2020 (abstract only; closed) |

## 2. Targeted lookups (Crossref bibliographic query, 3 rows each)

These were run to resolve DOIs of known candidate papers. The first-ranked record was checked by hand against title and authors.

| Lookup | Result |
|---|---|
| Quickenden & Tilbury, respiratory-deficient yeast luminescence | 10.1111/j.1751-1097.1983.tb04482.x and 10.1016/1011-1344(91)80055-m. The 1991 paper is used, because it has a PubMed abstract. |
| Hideg, Kobayashi & Inaba 1991, spinach leaf mitochondria | 10.1016/0005-2728(91)90005-9. Paywalled; no abstract found in Europe PMC or PubMed. Dropped. |
| Adimora, Jones & Kemp 2010 | 10.1089/ars.2009.2968 |
| Bielski et al. 1985, HO₂/O₂•⁻ reactivity | 10.1063/1.555739. Closed; not used. |
| Wilkinson et al. 1995, singlet oxygen rate constants | 10.1063/1.555965. Closed; not used. |
| Klug & Daum 2014 | 10.1111/1567-1364.12141. Publisher PDF returned 403 and the abstract was not usable. Dropped. |
| Yin, Xu & Porter 2011 | 10.1021/cr200084z. Closed. Dropped. |
| Russell 1957 | 10.1021/ja01571a068. Closed; not used. |
| Kanofsky 1989; Cadenas & Sies 1984 (Methods Enzymol.) | Closed; not used. |
| Salvador et al. 1995; Antunes et al. 1996 | Found; abstracts read. |
| Kobayashi et al. 1999, rat brain | Found; not taken forward. |
| Phenol red / riboflavin medium luminescence | No relevant record. |

## 3. Citation chasing

Crossref reference lists were retrieved for:

- Crowther et al. 2026 (10.1002/nap2.70340): 150 references.
- Crogman et al. 2026 (10.3390/biophysica6050087): 33 references.

Both lists were screened by DOI and title. Taken forward: Cadenas1980smp (10.1042/bj1860659), Burgos2017onco (10.18632/oncotarget.23175), Kobayashi2014 (10.1371/journal.pone.0105700), Mould2024 and Havaux2022. Forward citation searches (works citing a key paper) were not run in this pass. The coordinator's earlier searches M23–M29 did run them and are not repeated here.

**Added after checker review (2026-12-02).** The checker found Tikhonova et al. 2020 (10.1016/j.freeradbiomed.2020.06.014) by Europe PMC queries. I reran my own versions (E13–E16 above), and E16 returns it. The abstract was read from Europe PMC (PMID 32763412); OpenAlex lists the paper as closed. Chasing the group one step:

- `AUTH:"Grinevich AA" AND (chemiluminescence OR model)`: 7 records.
- `AUTH:"Safronova VG" AND chemiluminescence`: 12 records.

Abstracts for the group's 2018 (10.1016/j.imbio.2017.10.020), 2024 (10.1016/j.freeradbiomed.2024.03.006) and 2025 (10.1016/j.freeradbiomed.2025.08.026) papers describe kinetic parameters and ROC or statistical analysis but no mathematical model. No earlier model paper by the group was found. The other records are not about chemiluminescence modelling.

## 4. Additional sources added by judgement (not from a logged query)

These were added from knowledge of the field, then verified in Crossref and OpenAlex:

- Gauthier2013, Kembro2013 and Bazil2016: these DOIs were named in the coordinator's M23–M25.
- Wagner2013 and Doskey2016: H₂O₂ removal across cell lines.
- Egner et al. 2002 (PNAS, mitochondrial volume in yeast): dropped, because no OpenAlex record resolved and no copy was retrieved.

## 5. Retrieval attempts

Retrieval is recorded per source in `papers/index.csv`. The attempts were tried in this order:

1. Europe PMC PDF render. Every attempt returned HTTP 403.
2. Publisher PDF via the OpenAlex `best_oa_location`.
3. The PMC OA web service. It returned 404 pages to these requests.
4. Europe PMC `fullTextXML`. This worked for open-access-subset articles.
5. The PMC article HTML page. PMC PDFs are behind a reCAPTCHA challenge, which was not circumvented.
6. Repository copies (Leiden; arXiv).

Older Biochemical Journal and PNAS articles exist in PMC only as scanned page images. They were recorded as not retrieved and read from abstracts.

## 6. Limits of this search

- **Screening.** One screener, and no dual screening. Screening was on title and abstract.
- **Capped results.** Federated searches return capped, relevance-ranked results, so a relevant record ranked below the cap would be missed.
- **Europe PMC Boolean queries.** E01–E07 and E09–E10 returned mostly off-target records; see the "Taken forward" column. Absence of a relevant record there is weak evidence.
- **Not searched:**
  - Scopus and Web of Science: no access.
  - Google Scholar: no API.
  - eLibrary.ru and Russian-language journal archives (*Biofizika*, *Biokhimiya*): need login or are not indexed by these tools.
  - CNKI.
  - Dissertations.
  - SPIE and URSI proceedings beyond what the indexes return.
- **Russian-language chemiluminescence-kinetics literature.** Covered only through English-language reviews (Romodin 2021/2022), Springer English translations at abstract level (Vladimirov 2011), and one English-language journal paper at abstract level (Sharov 1996). The 1973 Vladimirov, Gutenev and Kuznecov modelling paper (*Biofizika* 18(6)) was not obtained.
- **Supplementary files.** Burgos 2017 (Oncotarget) and Vahalová 2021 supplementary files were not opened. The Mould 2026 dataset files were not downloaded.
- **Recent preprints.** Preprints from late 2026 may be missing from the indexes.

## 7. Local index and library records (2026-12-02)

- **paper-search `index_paper`.** Run once for each of the 60 DOIs in `references/references.bib`. The DataCite DOIs used `source=datacite`. All 60 calls returned "Indexed". A `search_local` check found Crogman2026 and the Mould 2026 dataset.
- **Zotero.** Created a new collection `ros-photon-sim` (key 8VQA6AAM) and 60 new items in it (59 in the first pass, Tikhonova2020 after checker review), tagged `ros-photon-sim`, built from the same Crossref and DataCite records. Before creating them, the library was searched by title for each source and none was found, so no existing item was linked, edited or moved.
- **Nodus.** No graph was built, by operator decision relayed by the coordinator. The active vault belongs to another project, and the gateway exposes no tool that creates a graph. Nothing was written to Nodus.

## 8. Searches for the model specification (docs/model-spec.md)

Run by the spec-theorist session (claude:30298f20), Cadre room thr_c1c26abcdfcc4d7993d1b75478e97a3a, on 2026-12-02 06:15–06:30 UTC. One screener, screening on title and abstract.

**Purpose.** To check two framings that came from the coordinator's recollection: effective-theory modelling, and defect-relaxation models of the low-energy excess in cryogenic detectors. The searches looked for the papers those framings rest on. They were not a systematic review of either field.

**Tools.** `paper-search` `search_papers` restricted to arXiv and INSPIRE unless marked federated; arXiv PDF and abstract pages; Crossref and DataCite REST APIs for bibliographic records. Requests carried a generic client string and no personal details. Institutional-access tools and shadow libraries were not used.

"Returned" is the number of records returned with a cap of 12 (L01–L06, E01–E05), 6 (L07–L09, E06–E10) or 8 (Q1–Q4).

| ID | Source | Query | Returned | Taken forward (citation key) |
|---|---|---|---:|---|
| S-L01 | paper-search, arxiv + inspire | `low energy excess cryogenic detectors defect relaxation` | 1 | Armatol2026 |
| S-L02 | paper-search, arxiv + inspire | `EXCESS workshop descriptions of rising low-energy spectra` | 1 | Adari2022 |
| S-L03 | paper-search, arxiv + inspire | `stress induced source of phonon bursts and quasiparticle poisoning` | 2 | AnthonyPetersen2024 |
| S-L04 | paper-search, arxiv + inspire | `defect recombination origin of low energy excess semiconductor detectors` | 1 | Nordlund2025 |
| S-L05 | paper-search, arxiv + inspire | `aluminum relaxation source of excess low energy events low threshold calorimeters` | 2 | Romani2024 (Armatol2026 again) |
| S-L06 | paper-search, arxiv + inspire | `low energy excess time dependence decay since cooldown warm-up scaling detector mass surface` | 0 | none (no records) |
| S-L07 | paper-search, arxiv + inspire | `Identification of the low energy excess in dark matter searches with crystal defects` | 2 | none (Heikinheimo et al. 2021, arXiv:2112.14495, screened and dropped: it concerns energy stored in defects at creation, not later release) |
| S-L08 | paper-search, arxiv + inspire | `Observations of the low energy excess in CRESST-III` | 6 | Angloher2022 |
| S-L09 | paper-search, arxiv + inspire | `low energy excess two-channel athermal phonon detector shared singles time dependence` | 1 | Chang2025 |
| S-E01 | paper-search, arxiv + inspire | `quantifying truncation errors in effective field theory Bayesian` | 6 | Furnstahl2015 (Melendez et al. 2019, arXiv:1904.10581, downloaded, not read beyond the abstract, not cited) |
| S-E02 | paper-search, arxiv + inspire | `introduction to effective field theory lectures decoupling integrating out heavy degrees of freedom` | 0 | none (no records) |
| S-E03 | paper-search, arxiv + inspire | `how to renormalize the Schrodinger equation` | 2 | Lepage1997 |
| S-E04 | paper-search, arxiv | `quasi-steady-state approximation timescale separation small parameter singular perturbation chemical kinetics` | 0 | none (no records) |
| S-E05 | paper-search, arxiv + inspire | `effective theory explicit Delta resonance breakdown scale missing degree of freedom chiral` | 0 | none (no records) |
| S-E06 | paper-search, arxiv + inspire | `Introduction to Effective Field Theories Manohar Les Houches` | 1 | Manohar2020 |
| S-E07 | paper-search, arxiv + inspire | `Introduction to effective field theory Burgess` | 6 | Burgess2007 |
| S-E08 | paper-search, arxiv | `quasi-steady-state approximations revisited timescales small parameters enzyme kinetics` | 0 | none (no records) |
| S-E09 | paper-search, arxiv + inspire | `Quantifying correlated truncation errors in effective field theory Gaussian process` | 2 | none new |
| S-E10 | paper-search, inspire | `Delta resonance explicit degree of freedom chiral effective field theory convergence breakdown scale` | 1 | none (off-target) |
| S-Q1 | paper-search federated | `quasi-steady state reduction Tikhonov chemical reaction networks` | 8 | Feliu2019 (arXiv:1908.11270, via its ADS record) |
| S-Q2 | paper-search, arxiv | `quasi-steady-state approximation Michaelis-Menten validity small parameter` | 0 | none (no records) |
| S-Q3 | paper-search, arxiv | `Tikhonov Fenichel singular perturbation reduction reaction networks slow fast` | 0 | none (no records) |
| S-Q4 | paper-search federated | `stretched exponential relaxation distribution of relaxation times power law decay delayed luminescence` | 8 | none (off-target) |

**Retrieval.** All twelve sources taken forward were fetched as arXiv PDFs and read through text extracted with `pdftotext`. The arXiv version is the one read in every case; journal versions were not compared. How much of each was read is in `evidence/claim-ledger.csv` (rows C56–C66). Local copies are listed in `papers/index.csv`.

**Also read for the specification.** Bazil2016 (already in the library) was searched by keyword for passages on membrane potential, uncoupling and radical production. Vahalova2021 was re-read in full, and its Fig. 4 was viewed.

**Limits.**

- Several queries returned nothing from the arXiv and INSPIRE back-ends (S-L06, S-E02, S-E04, S-E05, S-E08, S-Q2, S-Q3). An empty result here says little about the literature.
- The chemical-kinetics literature on quasi-steady-state reduction is represented by one preprint (Feliu2019). The classical papers it cites (Tikhonov 1952; Segel and Slemrod 1989) were not read.
- Literature on distributed activation barriers outside the detector field (glasses, annealing kinetics, delayed luminescence) was not searched. The specification attributes the 1/t result to Romani2024 only.
- No source was found, or looked for beyond S-Q4, that applies either framing to photon emission from cells.
- **Local index and library.** `index_paper` was run for the twelve new records (12 of 12 returned "Indexed"). No Zotero tool was available in this session, so no Zotero items were created.
