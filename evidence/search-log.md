# Search log: prior-work review (ros-photon-sim)

Run by the review-author session.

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

Run by the spec-theorist session, on 2026-12-02 06:15–06:30 UTC. One screener, screening on title and abstract.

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


# Search log: model v2 design note (docs/model-v2-design.md)

Run by the v2-researcher session (<session>), Cadre room <room>, 2026-12-04 (UTC). Requests carried a generic client string and no personal details. Downloads are under `<scratch>/model-v2/`, one new directory each, with a SHA256 file. Verbatim passages for every ledger row from C69 on are in the researcher's working file `<scratch>/model-v2/drafts/evidence-draft.md` ("drafts/evidence-draft.md" in the ledger notes).

## V1. Retrievals for the setup of [Vahalova2021] (no search queries)

| ID | Source | Request | Result | Local copy |
|---|---|---|---|---|
| V1-01 | main checkout papers/ | copy of Vahalova2021.pdf (fetched 2026-12-02) | read in full, every page | model-v2/vahalova2021-paper/ |
| V1-02 | static-content.springer.com | Supplementary Information of 10.1038/s41598-021-89753-9 (MOESM1) | HTTP 200, PDF, 3 pages; read in full | model-v2/vahalova2021-supp/ |
| V1-03 | Zenodo REST API | /api/records/4382343 | metadata: title, one-sentence description, cc-by-4.0, one file A1501-data.zip (2,430,495 bytes). Archive not downloaded or opened (task rule) | model-v2/zenodo-4382343-record/record.json |
| V1-04 | main checkout papers/ | copy of Bereta2021.pdf | Methods in full; Results passages on oxygen; Data availability | model-v2/bereta2021-paper/ |
| V1-05 | static-content.springer.com | Supplementary Information of 10.1038/s41598-020-79668-2 (MOESM1) | HTTP 200, PDF, 4 pages; text read in full, figures not digitised | model-v2/bereta2021-supp/ |

Keyword searches inside the two Vahalova2021 texts, used for statements of absence (main text / supplement hits): probe 1/0, calibrat 1/1 (glucose kit), electrode 0/0, Clark 0/0, sensor 0/0, dissolved 0/0, zero 0/0, polarograph 0/0, headspace 0/0, kLa 0/0, stock 0/0, volume 0/0, filter 1/1 (filtered air), dark 2/0 (dark room, dark condition).


## V2. Searches by agent, batch 2 (2026-12-04)

Run by search subagents of the researcher session; each recorded its queries as below. "Returned" is the service's hit count; "screened" is how many titles or abstracts were read. Verbatim passages: drafts/evidence-draft.md, E2. The manufacturer documents (MettlerToledo2012InPro6800, SartoriusBiostatA) have no DOI and no open licence; only short excerpts are quoted. The directory of SartoriusBiostatA is model-v2/Sartorius2015Biostat/ (the year in that name is a guess and is not used in the key).

### V2-d. Probe artefacts (candidate d)

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| E1 | Europe PMC REST (resultType=lite) | dissolved oxygen electrode response time bioreactor membrane fouling polarographic AND OPEN_ACCESS:y | 3 | 3 | Cui2025 |
| E2 | Europe PMC REST | optical dissolved oxygen sensor luminescence quenching bioreactor fermentation AND OPEN_ACCESS:y | 31 | 25 | Cui2025, Quaranta2012, Kirk2013 |
| E3 | Europe PMC REST | dissolved oxygen probe calibration drift antifoam bioreactor AND OPEN_ACCESS:y | 9 | 9 | none (Pappenreiter2019 found via E3/E8-type hits, see E5) |
| E4 | Europe PMC REST | Clark oxygen electrode oxygen consumption stirring dependence AND OPEN_ACCESS:y | 164 | 25 | none (mitochondrial respirometry/sensor-device hits) |
| E5 | Europe PMC REST | polarographic dissolved oxygen probe response time t90 membrane bioreactor AND OPEN_ACCESS:y | 0 | 0 | - |
| E6 | Europe PMC REST | dissolved oxygen electrode antifoam fouling reading bioreactor AND OPEN_ACCESS:y | 0 | 0 | - |
| E7 | Europe PMC REST | dissolved oxygen sensor air saturation calibration zero nitrogen fermentation AND OPEN_ACCESS:y | 111 | 25 | none |
| E8 | Europe PMC REST | oxygen electrode lag time kLa dynamic method probe response AND OPEN_ACCESS:y | 12 | 12 | none (Pappenreiter2019 was reached from the E3 result list: PMC6712683) |
| E9 | Europe PMC REST | optical oxygen sensor drift photobleaching cross-sensitivity bioprocess AND OPEN_ACCESS:y | 14 | 14 | Cui2025 |
| E10 | Europe PMC REST | antifoam effect on dissolved oxygen probe signal fermenter AND OPEN_ACCESS:y | 27 | 12 | none |
| E11 | Europe PMC REST | antifoam oxygen electrode membrane coating reading AND OPEN_ACCESS:y | 2 | 2 | none |
| E12 | Europe PMC REST | polarographic oxygen electrode Clark stirrer sensitivity yeast culture AND OPEN_ACCESS:y | 1 | 1 | none |
| W1 | WebSearch tool | Sartorius Biostat A plus operating manual DO sensor polarographic ISM pO2 electrode | 8 results | 8 | Sartorius BIOSTAT A brochure (sartorius.com) |
| W2 | WebSearch tool | Mettler Toledo InPro 6800 polarographic oxygen sensor datasheet response time zero current calibration air | 9 results | 9 | InPro 6800 manual (mt.com) |

Not used: the Biostat Aplus operating-manual copy on a third-party host (f.machineryhost.com) and yumpu/manualzz mirrors, because redistribution rights are unclear; not downloaded. Pappenreiter2019 (PMC6712683) appeared in the E3 results.

**Not found** (agent d; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- Open primary study quantifying an antifoam effect on a polarographic or optical DO probe reading: not found in 23 screened records (E3, E6, E10, E11). Only the one second-hand sentence in Kirk2013 (claim 8).
- Open, citable value for typical t90 of a Biostat A plus polarographic probe: not found in 8 screened records (W1: 8 screened; E5 returned 0). Only other-product numbers (claims 2).
- Which DO probe was fitted to the Biostat Aplus used in the study, and whether it was polarographic: not found in 8 screened records (W1), and not stated in the 2 sources read that describe that bioreactor (Vahalova2021 with its supplement; SartoriusBiostatA); the manufacturer brochure only lists options (claim 10). The Aplus operating manual (part 85037-540-79) was found only on a third-party host and was not downloaded; its DO calibration chapter was therefore not read. A web-search summary (not a source I read) said it describes two-point calibration with nitrogen zero, which I did not verify.
- Meaning of an uncalibrated "a.u." DO signal specifically: not searched for as a separate query; not stated in the 6 sources read for (d); claim 5 gives only the general "percent of calibration point" principle.
- Interaction of DO probe reading with glucose-to-ethanol diauxic transitions or with cell density in yeast cultures: not found in 29 screened records (E12: 1; E1: 3; E4: 25).

### V2-ce. Optics and spectra (candidates c, e)

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| E1 | Europe PMC search (core) | `"ultraweak photon emission" AND (yeast OR Saccharomyces)` | 16 | 16 | none new (Crowther2026 already indexed) |
| E2 | Europe PMC | `(spectrum OR spectral) AND (autoluminescence OR "ultra-weak" OR "ultraweak" OR "low-level chemiluminescence") AND (yeast OR Saccharomyces)` | 84 | 25 | Vahalova2021 (re-read for new passages) |
| E3 | Europe PMC | `Quickenden AND (yeast OR Saccharomyces) AND luminescence` | 15 | 15 | Quickenden 1974/1976/1983/1985/1991, Tilbury 1992 (all closed; abstracts) |
| E4 | Europe PMC | `Nerudova AND (yeast OR "ultra-weak")` | 2 | 2 | none (Nerudova 2015 not indexed by Europe PMC) |
| E5 | Europe PMC | `(turbidity OR "optical density" OR scattering) AND Saccharomyces AND "light scattering" AND wavelength AND "cell density"` | 137 | 25 | Pinto2024, Tunnermann2026 |
| E6 | Europe PMC | `(Quickenden OR Tilbury) AND luminescence AND (yeast OR Candida OR Saccharomyces)` | 17 | 17 | Tilbury1992 |
| E7 | Europe PMC | `("optical density" OR OD600) AND (yeast OR Saccharomyces) AND ("cells/mL" OR "cells per mL") AND (wavelength OR "light scattering" OR absorbance)` | 6407 | 25 | none (titles irrelevant: strain/drug studies) |
| E8 | Europe PMC | `(bioluminescence OR luminescence) AND (turbid OR turbidity OR "light scattering" OR "inner filter") AND (yeast OR "cell density" OR suspension) AND (attenuation OR quenching OR "self-absorption")` | 2585 | 25 | none (Melikov2026, NanoLuc in organ homogenates, screened by title only, not read) |
| E9 | Europe PMC | `("singlet oxygen" OR "dimol") AND (emission OR chemiluminescence) AND (yeast OR cells) AND (oxygen OR hypoxia OR anoxia) AND (spectrum OR spectral)` | 8575 | 25 | none (dominated by photodynamic-therapy papers) |
| E10 | Europe PMC | `"photon emission" AND (oxygen OR hypoxia OR anoxia OR nitrogen) AND (yeast OR "Saccharomyces" OR "mitochondria") AND (ultraweak OR "ultra-weak" OR "low-level")` | 416 | 25 | Crowther2026 (re-read) |
| E11 | Europe PMC | `"delayed luminescence" AND Saccharomyces` | 20 | 20 | none (delayed luminescence is outside topics c and e) |
| E12 | Europe PMC | `("triplet carbonyl" OR "triplet excited carbonyl" OR "excited carbonyl") AND oxygen AND (quench* OR quenching) AND (chemiluminescence OR "photon emission") AND (lipid peroxidation OR cells)` | 30 | 15 | Gomes2026, Mano2014 (via text search) |
| E13 | Europe PMC | `(luciferase OR bioluminescence) AND ("light attenuation" OR "light scattering" OR "self-absorption" OR "inner filter") AND ("cell density" OR "optical density" OR turbid*) AND (yeast OR bacteria OR cells)` | 2187 | 15 | none |
| E14 | Europe PMC | `"ultra-weak photon emission" AND (spectrum OR spectra OR spectral) AND (review) AND ("singlet oxygen" OR "triplet carbonyl")` | 26 | 15 | none new |
| E15 | Europe PMC | `biophoton AND (cell density OR "cell concentration" OR "number of cells") AND (intensity) AND (linear OR proportional OR saturat*) AND (suspension OR culture)` | 41 | 15 | none |
| E16 | Europe PMC | `(yeast OR Saccharomyces) AND (chemiluminescence OR autoluminescence OR "photon emission") AND (oxygen OR anaerobic OR aerobic OR hypoxia)` | 9255 | 15 | none new |
| O1 | OpenAlex works search | `Nerudova optical spectral analysis ultra-weak photon emission tissue culture yeast` | 13 | 13 | none open |
| O2 | OpenAlex | `Quickenden luminescence Saccharomyces cerevisiae spectrum` | 41 | 15 | none open |
| O3 | OpenAlex | `yeast optical density wavelength dependence light scattering cell number Saccharomyces absorbance 600 nm calibration` | 282 | 15 | Myers2013, Stevenson2016 (Kunze2014 fetched, read, dropped as off-topic) |
| O4 | OpenAlex | `ultraweak photon emission yeast oxygen dependence spectrum triplet carbonyl singlet oxygen` | 16 | 15 | none new |
| O5 | OpenAlex | `biophoton emission cell density dependence suspension self-absorption` | 51 | 15 | none |
| O6 | OpenAlex | `yeast ultraweak luminescence intensity proportional cell concentration culture density photomultiplier` | 8 | 8 | none new |
| O7 | OpenAlex | `photon emission from turbid cell suspension attenuation scattering absorption bioluminescence bacteria optical density correction` | 22 | 15 | none |
| C1 | Crossref works | `query.bibliographic=Nerudova optical spectral analysis of ultra-weak photon emission from tissue culture and yeast cells` (rows=5) | 1194631 (total, unranked; top 5 shown) | 5 | Nerudova2015 (DOI 10.1117/12.2069897), Cervinkova2014 |
| P1 | PubMed efetch | PMIDs 772727, 6342010, 3892556, 4607411 | 4 | 4 | no abstract exists in PubMed for these four |
| D1 | Europe PMC / OpenAlex DOI lookups | DOI:"10.1111/j.1751-1097.1976.tb07242.x", 1983 (…tb04482.x), 1985 (…tb03534.x), 1991 (10.1016/1011-1344(91)80055-m), Tilbury 1992 (10.1002/bio.1170070404), 1974 (10.1016/0006-291x(74)90306-4) | 6 DOIs | 6 | abstracts available only for 1991 and 1992 (1983, 1985 abstracts from the parallel agent's copies); none open access |
| W1 | WebSearch | `Nerudová "Optical spectral analysis of ultra-weak photon emission from tissue culture and yeast cells" SPIE 9450` | about 10 hits | 10 | SPIE landing page only (no open full text); a ResearchGate snippet was not used |
| W2 | WebSearch | `Quickenden Tilbury yeast luminescence spectrum exponential stationary phase lipid peroxidation oxygen open access repository` | about 10 hits | 10 | none (no open copy of any Quickenden paper) |

**Not found** (agent ce; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- Open full text of any Quickenden or Tilbury paper (1974, 1976, 1983, 1985, 1991, 1992) or of Nerudova et al. 2015: not found in 86 screened records (E3, E6, O1, O2, W1, W2, D1). All closed; abstracts used where they exist. The Quickenden and Que Hee 1976 paper (growth-phase spectrum) has no abstract in Europe PMC, PubMed or Crossref (P1, D1), so its content is not available to me.
- A measurement of how detected spontaneous photon emission scales with cell density in a stirred, aerated, turbid yeast culture (linear, saturating or falling), and any self-absorption or inner-filter correction for yeast UPE: not found in 93 screened records (E8, E13, E15, O6, O7, O5). The only density-dependence data is the induced-emission result in a shallow dish (C-8), and the only statements about optical losses are qualitative (C-7, E-9). No bioluminescence or chemiluminescence work in turbid yeast suspensions was identified either.
- Absorption or scattering spectra (300 to 650 nm) of S. cerevisiae suspensions: not found in 65 screened records (E5, E7, O3). Only bacterial spectra (Myers2013) and OD600-only yeast calibrations (Pinto2024, Myers2013 Table 1) were obtained. The Fukuda 2023 paper cited by Pinto2024 for the effect of cell size on absorption was not read by me (another process holds a copy in the scratch directory).
- An OD600 to cells/mL value for S. cerevisiae with an unambiguous unit in extracted text: Myers2013 gives a number whose unit exponent is ambiguous (C-6); Pinto2024 gives slopes only in a figure.
- Quantitative oxygen-partial-pressure dependence of the triplet-carbonyl versus singlet-oxygen emitter mix in yeast or any cells: not found in 85 screened records (E9, E12, E14, E16, O4). Only qualitative statements (E-7) and the anaerobic-abolition observations of Quickenden and Tilbury (E-3, E-4, E-5) were obtained.
- Singlet-oxygen dimol/monomol emission measured from yeast cells in the 634 to 703 nm window beyond the 1985 abstract's attribution: not found; the Nerudova abstract states no known emitter for 550 to 600 nm.

### V2-g. Triplet quenching by oxygen (candidate g)

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Q1 | Europe PMC search (lite) | triplet acetone isobutyraldehyde peroxidase chemiluminescence oxygen | 7 | 7 | Gomes2026, Mano2014, Baader1985 (abstract); Dunford 1984, Schulte-Herbrüggen 1989, Velosa 2007 paywalled, not read |
| Q2 | Europe PMC search (lite) | tetramethyl-1,2-dioxetane triplet acetone oxygen quenching chemiluminescence | 7 | 7 | Mano2014 |
| Q3 | Europe PMC search (lite) | triplet carbonyl quenching by molecular oxygen rate constant ketone laser flash photolysis | 49 | 25 | none (environmental/synthetic photochemistry reviews; Zhu 2026 PMC13614200 read, only amine/phenol quenchers, no O2 k) |
| Q4 | Europe PMC search (lite) | lipid peroxidation chemiluminescence oxygen concentration dependence | 1245 | 25 | none (ferroptosis papers, off topic) |
| Q5 | OpenAlex works search | triplet benzophenone quenching by oxygen rate constant laser flash photolysis | 646 | 15 | none (no open copy giving k(O2) for a ketone) |
| Q6 | OpenAlex works search | chemiluminescence oxygen concentration triplet acetone dioxetane decrease oxygen quenching | 88 | 15 | Mano2014; Angelé-Martínez 2022 read, no O2 passage; Cilento 1984 PAC and Turro 1973 PAC open per OpenAlex but download blocked |
| Q7 | Europe PMC search (lite) | "triplet" AND "oxygen" AND "chemiluminescence" AND (dioxetane OR peroxidase) AND "ultraweak" | 23 | 23 | Crowther2026, Boveris1980, Cadenas1981 (abstracts), Gomes2026 |
| Q8 | OpenAlex works search | lipid peroxidation low-level chemiluminescence dependence on oxygen partial pressure | 943 | 15 | Lloyd1979 (abstract); Havaux 2022 PMC9312247 read, no O2-dependence passage |
| Q9 | Europe PMC search (lite) | ultraweak photon emission oxygen concentration hypoxia anoxia increase decrease cells | 0 | 0 | none |
| Q10 | Europe PMC search (lite) | "triplet" AND ("benzophenone" OR "acetone") AND "quenching by oxygen" AND "rate constant" AND OPEN_ACCESS:y | 20 | 20 | none (photocatalysis/phototherapy papers) |
| Q11 | Europe PMC search (lite) | "triplet acetone" AND (lifetime OR "oxygen") AND OPEN_ACCESS:y | 7 | 7 | Gomes2026, Mano2014; Adam 1990 PMC1568003 read, no O2 passage |
| Q12 | OpenAlex works search | quenching of ketone triplet excited states by molecular oxygen diffusion-controlled rate constant solvent dependence | 1643 | 15 | Wenk2013; Wilkinson 1997 Pure Appl Chem 69:851 (IUPAC report on O2 quenching) identified but download blocked |
| Q13 | OpenAlex works search | triplet acetone phosphorescence lifetime oxygen quenching solution | 2422 | 15 | none |
| Q14 | Europe PMC search (core) | DOI:"10.1016/s0021-9258(17)39234-7"; DOI:"10.1042/bj1840149"; DOI:"10.1073/pnas.77.1.347"; DOI:"10.1042/bj1980645" (4 lookups, abstracts) | 1 each | 4 | all four (abstract only) |
| Q15 | Crossref works/<doi> | one lookup per source DOI (8) | 1 each | 8 | all |

(Query strings for Q5, Q6, Q8, Q12, Q13 were passed to OpenAlex as the search parameter; the screened counts are the first 15 by relevance.)

**Not found** (agent g; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- A bimolecular rate constant k(O2) for quenching of triplet acetone, benzophenone or another named ketone triplet, stated as a number with solvent and temperature, in an open copy: not found in 90 screened records (Q3, Q5, Q10, Q12, Q13). The IUPAC report (Wilkinson, Pure Appl Chem 1997, 69:851, doi 10.1351/pac199769040851) is the likely source but its open PDF returned a challenge page; not read.
- Triplet acetone lifetime without O2 (deaerated) with solvent and temperature: not found in 34 screened records (Q1, Q11, Q10). Only 1.2 µs in air-equilibrated water, as a citation (Gomes2026).
- Visible chemiluminescence versus a graded [O2] series showing a fall at high O2 or a rise on O2 depletion, in the IBAL/peroxidase, dioxetane or lipid peroxidation literature: not found in 67 screened records (Q1, Q2, Q7, Q6, Q8). The only fall on O2 addition is the single O2-purge step in Mano2014 (TMD in CCl4). Other systems found show CL rising with O2 (Boveris1980, Cadenas1981; abstracts only).
- Singlet-oxygen dimol (634/703 nm) emission versus [O2] in a triplet-carbonyl system: not found in 37 screened records (Q7, Q11, Q2); only the review statement (Crowther2026) and the Boveris/Cadenas spectral attributions.
- Q9 (UPE with oxygen/hypoxia/anoxia in cells) returned 0 records.
- Papers identified but not read because the open copy was not retrievable by curl: Cilento 1984 Pure Appl Chem 56:1179 (10.1351/pac198456091179), Turro and Lechtken 1973 Pure Appl Chem 33:363 (10.1351/pac197333020363), Wilkinson 1997 (above), Baader 1985 full text.

### V2-t. Verification fetches by the theorist (<session>), 2026-12-04

Made to check abstract-only quotes against a copy the researcher did not make. Generic client, no private detail. Copies in model-v2/theorist-check/.

| ID | Service | Request | Returned | Used |
|---|---|---|---:|---|
| T-01 | Europe PMC REST | EXT_ID:1904918 (Quickenden1991) | 1 | 1 |
| T-02 | OpenAlex REST | works/doi:10.1117/12.2069897 (Nerudova2015) | 1 | 1 |
| T-03 | OpenAlex REST | works/doi:10.1109/radioelek.2014.6828445 (Cervinkova2014) | 1 | 1 |

### V2-D. Optics numbers (item D of the theorist: cells per OD600, turbidity spectrum, medium absorbance, inner filter)

Correction after review of PR #21 (2026-12-04): rows W5-W8 appeared twice; the first copies, which said less, are removed. "Screened" is at most "returned"; the screened figures of Q6, Q11, Q20, Q24 and Q29 are set to their returned counts. The "Not found" counts become 170 (was 180) and 79 (was 90); 50 is unchanged.

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Q2 | Europe PMC | yeast cell suspension turbidity wavelength dependence light scattering optical density spectrum | 124 | 15 (top of list) | no |
| Q1 | Europe PMC | yeast "cells per mL" "OD600" conversion Saccharomyces cerevisiae calibration | 18 | 15 (top of list) | no |
| Q3 | Europe PMC | YPD medium absorbance spectrum yeast extract peptone photo-oxidation OR autofluorescence | 1614 | 15 (top of list) | no |
| Q4 | Europe PMC | bioluminescence inner filter effect cell density light attenuation scattering suspension luciferase | 109 | 15 (top of list) | no |
| Q8 | Europe PMC | YPD medium background fluorescence absorbance spectrum yeast extract riboflavin | 23 | 15 (top of list) | no |
| Q10 | Europe PMC | light attenuation by cell suspension bioluminescence measurement correction cell density turbidity self-absorption | 32 | 15 (top of list) | no |
| Q7 | Europe PMC | yeast optical density wavelength dependence Mie scattering absorbance 400-700 nm cell suspension Saccharomyces | 21 | 15 (top of list) | no |
| Q9 | Europe PMC | yeast extract absorption spectrum photosensitizer riboflavin growth medium light exposure | 50 | 15 (top of list) | no |
| Q5 | Europe PMC | general calibration of microbial growth in microplate readers OD cell number yeast | 48 | 15 (top of list) | Stevenson2016 |
| Q6 | Europe PMC | Saccharomyces cerevisiae OD600 1 corresponds to cells/mL spectrophotometer path length calibration curve hemocytometer | 2 | 2 (all returned; logged as 20) | no |
| Q11 | Europe PMC | "inner filter" luminescence bacterial culture density light scattering luminometer | 4 | 4 (all returned; logged as 15) | no |
| Q13 | OpenAlex | inner filter effect bioluminescence high-density culture compensation | 296 | 10 (top of list) | Konstantinov1993; Zanzotto2006 (via link in web search W7) |
| Q14 | OpenAlex | yeast spectrophotometer wavelength dependence turbidity Saccharomyces cerevisiae absorbance 400 to 700 nm light scattering cells | 38 | 10 (top of list) | Myers2013 |
| Q15 | OpenAlex | YPD medium absorption spectrum background yeast extract peptone UV-visible | 301 | 10 (top of list) | no |
| Q16 | OpenAlex | bacterial bioluminescence light attenuation cell suspension absorption scattering luminescence per cell correction optical density | 49 | 10 (top of list) | no |
| Q12 | Crossref | Real-time compensation of the inner filter effect in high-density bioluminescent cultures | 686540 | 8 (top of list) | Konstantinov1993 (abstract) |
| Q20 | Europe PMC | yeast culture medium photosensitizer riboflavin light absorption YPD blue light hydrogen peroxide | 5 | 5 (all returned; logged as 15) | no |
| Q19 | Europe PMC | bioluminescence "optical density" correction attenuation of light by cells in suspension luminescence reporter yeast | 34 | 15 (top of list) | no |
| Q18 | Europe PMC | Robertson visible light alters yeast metabolic rhythms by inhibiting respiration | 47 | 5 (top of list) | no (Robertson2013 PNAS not OA in PMC, not relevant) |
| Q17 | Europe PMC | inner filter effect bioluminescent culture cell density luciferase signal attenuation yeast OR Escherichia OR Vibrio | 132 | 15 (top of list) | no |
| Q25 | OpenAlex | light attenuation in YPD medium optogenetics yeast blue light absorbance of medium | 12 | 10 (top of list) | no |
| Q22 | OpenAlex | yeast extract peptone medium optical absorption fluorescence spectra autofluorescence of culture media | 118 | 10 (top of list) | no |
| Q21 | OpenAlex | absorbance spectrum of growth media LB YPD yeast extract UV-visible scan 300-700 nm medium background | 65 | 10 (top of list) | no |
| Q23 | Europe PMC | "yeast extract" absorbance spectrum "YPD" medium "autofluorescence" fluorescence background microscopy OR plate reader | 18 | 15 (top of list) | no |
| Q24 | Europe PMC | culture medium absorption spectra LB YPD "yeast extract" attenuates blue light photoinhibition optogenetics light penetration | 0 | 0 (all returned; logged as 15) | no (0 hits) |
| Q26 | Europe PMC | Spectral characterization of yeast cells with an epitaxy-based UV-Vis optical sensor | 4 | 3 (top of list) | Bercu2006 (abstract only) |
| Q28 | OpenAlex | photo-oxidation of culture medium riboflavin tryptophan absorbance spectrum yeast extract light exposure medium | 145 | 10 (top of list) | no |
| Q31 | OpenAlex | absorbance spectra of microbial growth media blank subtraction complex medium yeast peptone 350-550 nm | 14 | 10 (top of list) | no |
| Q27 | Europe PMC | yeast extract Maillard browning absorbance 420 nm spectrum solution | 26 | 10 (top of list) | no |
| Q30 | Europe PMC | absorption spectrum of complex growth medium tryptone yeast extract LB 300-700 nm absorbance | 110 | 10 (top of list) | no |
| Q29 | Europe PMC | autofluorescence "YPD" medium excitation emission spectrum yeast extract riboflavin fluorescence background SC medium | 5 | 5 (all returned; logged as 10) | no |
| W1 | WebSearch | Saccharomyces cerevisiae OD600 cells per mL conversion factor 1 OD600 = 1-3 x 10^7 cells/mL open access | n/a (10 results) | 10 | BioNumbers BNID 100986 not fetched (secondary database); none taken |
| W2 | WebSearch | yeast cell suspension absorbance spectrum wavelength dependence of turbidity scattering Saccharomyces cerevisiae 400-700 nm | n/a (10 results) | 10 | Fukuda2023 (PMC9883461); IOP "Turbidity of Saccharomyces cerevisiae" (CC-BY 3.0) found but publisher returned HTTP 403 to curl, not retrieved |
| W3 | WebSearch | YPD medium absorbance spectrum UV-Vis yeast extract peptone absorbance 300-650 nm | n/a (10 results) | 10 | no; Logg2022 Bio-protocol (PMC8799682) tried, Europe PMC returned HTTP 500 and it was not read |
| W4 | WebSearch | bioluminescence light attenuation by dense cell suspension absorption scattering correction luminescence decreases with cell density yeast OR bacteria | n/a (10 results) | 10 | Konstantinov1993, Myers2013 (candidates) |
| W5 | WebSearch | yeast extract solution UV-visible absorption spectrum 300-600 nm absorbance peak 260 nm tail visible Maillard browning open access | n/a (10 results) | 10 | Bercu2006 surfaced (abstract only) |
| W6 | WebSearch | YPD medium absorbance spectrum blank scan plate reader yeast growth medium absorbs light below 500 nm | n/a (10 results) | 10 | no |
| W7 | WebSearch | inner filter effect luciferase yeast cell density luminescence signal decreases scattering OD normalization open access | n/a (10 results) | 10 | Zanzotto2006 pdf link surfaced |
| W8 | WebSearch | ultraweak photon emission yeast culture cell density self-absorption optical density photon counting | n/a (10 results) | 10 | no (Vahalova2021 already in repository, not re-fetched) |

Other calls: Crossref DOI lookups for each source (api.crossref.org/works/<doi>); Europe PMC fullTextXML for PMC5153849, PMC3663833, PMC9883461; direct PDF fetch of https://web.mit.edu/biology/sinskey/www/Zanzotto06.pdf; Europe PMC core record for the Bercu2006 abstract not needed (Crossref abstract present).
A search of the repository index (papers/index.csv, review/prior-work.md, read-only) for these authors/terms found no duplicates.

**Not found** (agent D; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- An absorbance spectrum (300-650 nm) of YPD, yeast extract or peptone solutions: not found in 170 screened records (Q3, Q8, Q9, Q20-Q25, Q27-Q31, W3, W5, W6). Only the qualitative statement in C7 (complex media absorb at 350-550 nm; Myers2013) and no numbers. Mammalian-medium photo-oxidation literature surfaced (Q28) but was not read and is a different medium.
- A measured wavelength dependence of OD (turbidity) of S. cerevisiae suspensions over 300-650 nm: not found in 50 screened records (Q2, Q7, Q14, W2). Closest: Bercu2006 abstract (cells in PBS, 250-500 nm, abstract only, C8) and E. coli spectra in Myers2013 (C4). The IOP Conf. Ser. paper "Turbidity of Saccharomyces cerevisiae: a proposed cell quantification method" (DOI 10.1088/1755-1315/456/1/012031, CC BY 3.0 per Crossref) uses red wavelengths per a search-engine summary only; the publisher returned HTTP 403 to curl and it was not retrieved or read.
- Cells per mL per OD600 with the spectrophotometer path length stated: not found; Fukuda2023 names the instrument (Biowave CO8000) but the text read does not state the path length; Stevenson2016 gives the yeast calibration in a figure that was not extracted. BioNumbers BNID 100986 (about 3e7 cells/mL at OD600 = 1, citing a methods chapter) surfaced in W1 but was not fetched or read.
- A yeast-specific measurement or model of luminescence versus cell density through scattering/absorption: not found in 79 screened records (Q10, Q11, Q17, Q19, W4, W7, W8). Only bacterial (E. coli lux) sources found (Konstantinov1993 abstract only; Zanzotto2006 second-hand numbers). The primary Konstantinov1993 numbers (OD scale, path length, fiber geometry) were not read.
- Bio-protocol Logg et al. 2022 (DOI 10.21769/bioprotoc.4292, yeast growth under visible light) was tried but Europe PMC returned HTTP 500 for its full text; not read.

Zanzotto2006 was read from an author-hosted copy with no open licence; it is not redistributed.

## V3. Searches by agent, batch 3 (2026-12-04)

### V3-b. Sources of reactive oxygen, fermenting against respiring S. cerevisiae (candidate b)

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Q1 | Europe PMC REST search (resultType=lite, pageSize=25) | Maslanka Zadrag-Tecza Kwolek-Mirek 2020 yeast reactive oxygen species | 3 | 3 (titles of first 3 records) | Maslanka2020 |
| Q2 | Europe PMC REST search (resultType=lite, pageSize=25) | Yno1 Aim14 NADPH oxidase yeast Rinnerthaler | 2 | 2 (titles of first 2 records) | Rinnerthaler2012 (abstract only) |
| Q3 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae superoxide diauxic shift growth phase catalase SOD respiration | 29 | 12 (titles of first 12 records) | none |
| Q4 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast oxygen consumption rate glucose fermentation respiration diauxic shift per cell | 179 | 12 (titles of first 12 records) | none |
| Q5 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast lipid peroxidation stationary phase diauxic shift catalase Ctt1 Cta1 | 4 | 4 (titles of first 4 records) | none |
| Q6 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae hydrogen peroxide production fermentative growth Crabtree mitochondria | 40 | 12 (titles of first 12 records) | none |
| Q7 | Europe PMC REST search (resultType=lite, pageSize=25) | "Saccharomyces cerevisiae" AND ("diauxic shift") AND (superoxide OR "reactive oxygen species") AND OPEN_ACCESS:y | 268 | 14 (titles of first 14 records) | none |
| Q8 | Europe PMC REST search (resultType=lite, pageSize=25) | "Saccharomyces cerevisiae" AND "oxygen consumption" AND ("diauxic shift") AND OPEN_ACCESS:y | 97 | 14 (titles of first 14 records) | Tran2019; also Li2024, MillerFleming2025 downloaded, not used |
| Q9 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast ROS fermentative respiratory growth glucose exponential phase dihydroethidium mitochondria OPEN_ACCESS:y | 27 | 14 (titles of first 14 records) | Maslanka2020 (duplicate); Busti2016 downloaded, not used |
| Q10 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast mitochondrial respiration glucose repression oxygen consumption rate exponential phase nmol O2 per 10^7 cells OPEN_ACCESS:y | 53 | 14 (titles of first 14 records) | Bayliak2017 downloaded, not used |
| Q11 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast Ero1 oxidative protein folding hydrogen peroxide production | 246 | 14 (titles of first 14 records) | none |
| Q12 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast peroxisome hydrogen peroxide glucose catalase Cta1 Ctt1 growth phase activity | 25 | 14 (titles of first 14 records) | Martins2014; Kawalek2013 downloaded, not used (Hansenula polymorpha) |
| Q13 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast catalase superoxide dismutase activity exponential versus stationary phase lipid peroxidation TBARS | 32 | 14 (titles of first 14 records) | none |
| Q14 | Europe PMC REST search (resultType=lite, pageSize=25) | Ocampo Barrientos mitochondrial respiratory thresholds yeast chronological life span caloric restriction | 3 | 3 (titles of first 3 records) | Ocampo2012 (abstract only) |
| Q15 | Europe PMC REST search (resultType=lite, pageSize=25) | Postma enzymic analysis of the Crabtree effect glucose-limited chemostat cultures Saccharomyces cerevisiae | 12 | 10 (titles of first 10 records) | Postma1989 not fetched: directory belongs to another agent |
| Q16 | Europe PMC REST search (resultType=lite, pageSize=25) | Mesquita caloric restriction or catalase inactivation extends yeast chronological lifespan H2O2 superoxide dismutase | 11 | 10 (titles of first 10 records) | Mesquita2010 (abstract only); Weinberger2010 |
| Q17 | Europe PMC REST search (resultType=lite, pageSize=25) | Jakubowski oxidative stress during aging of stationary cultures of the yeast Saccharomyces cerevisiae | 20 | 10 (titles of first 10 records) | none |
| Q18 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast oxygen uptake rate batch culture glucose ethanol phase respiratory activity specific oxygen consumption mmol per g per h Saccharomyces | 196 | 10 (titles of first 10 records) | none |
| Q19 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae batch culture exponential stationary phase catalase activity SOD activity lipid peroxidation glucose OPEN_ACCESS:y | 26 | 10 (titles of first 10 records) | none |
| Q20 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae glucose repression CTT1 CTA1 SOD2 expression diauxic shift catalase activity increase post-diauxic | 5 | 5 (titles of first 5 records) | none |
| Q21 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast mitochondrial superoxide MitoSOX fermentative growth glucose versus respiratory growth glycerol ROS production mitochondria low | 5 | 5 (titles of first 5 records) | none |
| Q22 | Europe PMC REST search (resultType=lite, pageSize=25) | Zampar temporal system-level organization switch glycolytic to gluconeogenic operation yeast | 1 | 1 (titles of first 1 records) | Zampar2013 downloaded, no O2/ROS data, not used |
| Q23 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast batch culture specific oxygen uptake rate diauxic shift respiratory quotient ethanol consumption phase Saccharomyces cerevisiae OPEN_ACCESS:y | 8 | 8 (titles of first 8 records) | none |
| Q24 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae oxygen consumption rate per cell exponential glucose versus post-diauxic respiration increase fold OPEN_ACCESS:y | 16 | 10 (titles of first 10 records) | Cerulus2018 downloaded, no O2/ROS data, not used |
| Q25 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast glucose repression Crabtree effect respiration oxygen consumption cell number Seahorse exponential phase glucose | 4 | 4 (titles of first 4 records) | none |
| Q26 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae reactive oxygen species increase after diauxic shift respiration mitochondria superoxide DHE stationary entry OPEN_ACCESS:y | 4 | 4 (titles of first 4 records) | none |
| Q27 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast TBARS malondialdehyde lipid peroxidation exponential phase post-diauxic stationary phase Saccharomyces cerevisiae | 3 | 3 (titles of first 3 records) | none |
| Q28 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae NADPH oxidase Yno1 ROS glucose fermentation non-mitochondrial source superoxide | 7 | 7 (titles of first 7 records) | MontllorAlbalate2019 downloaded, not used |
| Q29 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast catalase activity glucose-grown cells respiratory growth derepression CTA1 CTT1 stationary phase increase activity Saccharomyces cerevisiae | 4 | 4 (titles of first 4 records) | none |
| Q30 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae superoxide dismutase Sod2 activity increase diauxic shift post-diauxic glucose repression Mn-SOD | 9 | 9 (titles of first 9 records) | none |
| Q31 | Europe PMC REST search (resultType=lite, pageSize=25) | yeast respiratory chain ROS production fermentative growth glucose low mitochondrial ROS Crabtree respiration repressed hydrogen peroxide Amplex Red | 0 | 0 (titles of first 0 records) | none |
| Q32 | Europe PMC REST search (resultType=lite, pageSize=25) | Saccharomyces cerevisiae oxygen consumption nmol O2 min 10^7 cells exponential phase glucose YPD Clark electrode OPEN_ACCESS:y | 14 | 10 (titles of first 10 records) | none |
| Q33 | Europe PMC REST search (resultType=core) | DOI:10.1073/pnas.1201629109 ; DOI:10.1016/j.cmet.2012.05.013 ; DOI:10.1073/pnas.1004432107 (abstract retrieval) | 1 each | 1 each | all three (abstract only) |
| Q34 | NCBI PMC OA service | oa.fcgi?id=PMC3316637, PMC3365156, PMC3397320, PMC2930563, PMC3552299 | 0 (all 404, not in OA subset) | 5 | none (no open full text) |
| Q35 | Crossref | /works/<DOI> for every downloaded source | 1 each | 15 | bibliographic fields |

Screening note: for each Europe PMC search I read the titles of the first 10-14 records returned, not all 25 and not all hitCount records.

Sources downloaded but not used are listed in the agent report (drafts/agent-b-ros-sources.md): Kawalek2013, Li2024, Bayliak2017, Zampar2013, Busti2016, MontllorAlbalate2019, Cerulus2018, MillerFleming2025.

**Not found** (agent b; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- Per-cell oxygen consumption rate (nmol O2/min per 1e7 cells, or qO2) in fermentative versus post-diauxic phase, in open full text: not found in 82 screened records (Q4, Q8, Q10, Q18, Q23, Q24, Q25, Q32). Tran2019 and MillerFleming2025 measured oxygen consumption but the text gives it only as a figure; Ocampo2012 abstract only. Postma1989 (qO2 in chemostats) was not read.
- Catalase (Cta1/Ctt1), SOD1/SOD2 or glutathione activity as a time course across the diauxic shift: not found in 68 screened records (Q3, Q12, Q13, Q19, Q20, Q29, Q30). Only single-time-point exponential data (Martins2014) and stationary-phase superoxide (Weinberger2010) were found.
- Lipid peroxidation (TBARS/MDA) versus growth phase in S. cerevisiae: not found in 31 screened records (Q5, Q13, Q19, Q27).
- Ero1/ER oxidative folding as a quantified H2O2 source in glucose-grown yeast: not found in 14 screened records (Q11); hits were mammalian or Komagataella papers.
- Peroxisomal H2O2 contribution in glucose-grown S. cerevisiae: not found in 14 screened records (Q12 gave a Hansenula polymorpha paper, Kawalek2013, not used).
- Mitochondrial H2O2 (Amplex Red) in fermenting yeast: not found in 12 screened records (Q31 returned 0 records; Q6 gave nothing usable).
- Jamieson 1998 Yeast review: not searched for by name and not retrieved. Full text of Rinnerthaler2012, Ocampo2012, Mesquita2010 and Jakubowski2000 (Q17) was not open via Europe PMC/PMC OA: abstract only, or not read.
- Direct quantification of a mitochondrial versus non-mitochondrial ROS split in glucose-fermenting yeast: not searched for as a separate query; only the inferential statement in Maslanka2020 (C1); no direct measurement found.

### V3-ds. Open datasets with photon-emission time series and co-measurements (scope item 4)

Correction after review of PR #21 (2026-12-04): the screened figure of MD1-9 is the sum of the returned counts, 24, not "25 unique"; the total of the first "Not found" item is 1,995, not 1,996, and its sums are labelled as unique or not de-duplicated.

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Z1 | Zenodo | q=ultraweak photon emission (size=25) | 38252 | 0 (OR semantics, superseded by Z11) | no |
| Z2 | Zenodo | q=ultra-weak photon emission | 52658 | 0 (superseded) | no |
| Z3 | Zenodo | q=biophoton | 241 | 25 (page 1 only; superseded by Z13) | no |
| Z4 | Zenodo | q=biological autoluminescence | 247802 | 0 (superseded by Z14) | no |
| Z5 | Zenodo | q=spontaneous photon emission | 49533 | 0 (superseded) | no |
| Z6 | Zenodo | q=chemiluminescence yeast | 5803 | 0 (superseded by Z19) | no |
| Z7 | Zenodo | q=photon counting cells oxygen | 151083 | 0 (superseded by Z17) | no |
| Z8 | Zenodo | q=delayed luminescence | 17485 | 0 (superseded by Z18) | no |
| Z9 | Zenodo | q=ultraweak photon emission oxygen | 62380 | 0 (superseded) | no |
| Z10 | Zenodo | q=biophoton hypoxia | 3357 | 0 (superseded) | no |
| Z11 | Zenodo | q="ultraweak photon emission" | 68 | 68 | 1135265 (known), 21997100 |
| Z12 | Zenodo | q="ultra-weak photon emission" | 76 | 76 | 21466493, 23158072, 13903556 |
| Z13 | Zenodo | q=biophoton* | 852 | 100 (first 4 pages cap; first 100 by relevance) | none new |
| Z14 | Zenodo | q="autoluminescence" | 4 | 4 | 4382343 (Vahalova2020data, re-found) |
| Z15 | Zenodo | q="spontaneous photon emission" | 5 | 5 | none |
| Z16 | Zenodo | q="ultraweak photon" | 85 | 85 | none new |
| Z17 | Zenodo | q="photon counting" AND (yeast OR cells) AND oxygen | 3 | 3 | none |
| Z18 | Zenodo | q="delayed luminescence" | 11 | 11 | none (no biological DL dataset; chemistry/materials) |
| Z19 | Zenodo | q="chemiluminescence" AND yeast | 4 | 4 | none |
| Z20 | Zenodo | q="photon emission" AND (hypoxia OR nitrogen) | 11 | 11 | none |
| Z21 | Zenodo | q="biophotons" | 213 | 100 | none new |
| Z22 | Zenodo | q="low-level chemiluminescence" | 1 | 1 | none |
| Z23 | Zenodo | q="ultraweak chemiluminescence" | 0 | 0 | - |
| Z24 | Zenodo | q="photomultiplier" AND (biological OR cells) AND luminescence | 3 | 3 | none |
| Z25 | Zenodo | q=biophoton* &type=dataset | 56 | 56 | 16813418, 17055579 (checked, not qualifying) |
| Z26 | Zenodo | q=biophotons &type=dataset | 7 | 7 | none new |
| Z27 | Zenodo | q="ultraweak photon emission" &type=dataset | 6 | 6 | as Z11 |
| Z28 | Zenodo | q="ultra-weak photon emission" &type=dataset | 3 | 3 | as Z12 |
| Z29 | Zenodo | q="ultraweak photon" &type=dataset | 7 | 7 | none new |
| Z30 | Zenodo | q="photon emission" AND (yeast OR "cell culture" OR mitochondria) &type=dataset | 0 | 0 | - |
| Z31 | Zenodo | q="photon counting" AND (oxygen OR respiration OR hypoxia OR "dissolved oxygen") &type=dataset | 0 | 0 | - |
| Z32 | Zenodo | q="dark count" AND (biological OR cells OR luminescence) &type=dataset | 0 | 0 | - |
| Z33 | Zenodo | q="delayed luminescence" &type=dataset | 2 | 2 | none |
| Z34 | Zenodo | q=autoluminescence &type=dataset | 1 | 1 | 4382343 |
| Z35 | Zenodo | q="spontaneous chemiluminescence" &type=dataset | 0 | 0 | - |
| Z36 | Zenodo | q="ultraweak" AND luminescence &type=dataset | 1 | 1 | none |
| Z37 | Zenodo | q=chemiluminescence AND (yeast OR "Saccharomyces") &type=dataset | 0 | 0 | - |
| Z38 | Zenodo | q="photon emission" AND antioxidant &type=dataset | 0 | 0 | - |
| DC1 | DataCite | query=ultraweak photon emission (page[size]=100) | 114 | 100 | see below |
| DC2 | DataCite | query=ultra-weak photon emission | 361 | 100 | |
| DC3 | DataCite | query=biophoton | 952 | 100 | |
| DC4 | DataCite | query=biological autoluminescence | 5 | 5 | |
| DC5 | DataCite | query=spontaneous photon emission | 1684 | 100 | |
| DC6 | DataCite | query=chemiluminescence yeast | 26 | 26 | |
| DC7 | DataCite | query=photon counting cells oxygen | 42 | 42 | |
| DC8 | DataCite | query=delayed luminescence | 211 | 100 | |
| DC9 | DataCite | query=ultraweak photon emission oxygen | 30 | 30 | |
| DC10 | DataCite | query=biophoton hypoxia | 4 | 4 | |
| (DC1-10 pooled) | DataCite | all of the above | 538 unique records retrieved | 538 titles, regex-filtered | 10.17632/p9strsym2t.1 (known), 10.17632/3f2ktvd2j2.2, 10.25824/redu/ua0uke, 10.6084/m9.figshare.32047500, figshare MOESM herbal-DL supplements (not time series), 10.5167/uzh-* (articles) |
| FS1-9 | Figshare | POST /v2/articles/search {"search_for": T}, T = ultraweak photon emission / ultra-weak photon emission / biophoton / biophotons / autoluminescence / spontaneous photon emission / delayed luminescence / chemiluminescence yeast / photon counting oxygen cells | 61 / 25 / 100 / 100 / 61 / 100 / 100 / 47 / 8 (API returns a list, no total; 469 unique) | 469 titles | 32047500, 20240643, 30598046, 9117308 (checked); PLoS figure/supplement items not datasets |
| DR1-9 | Dryad | /api/v2/search?q=T, same nine T as FS | 0 / 0 / 9 / 9 / 0 / 2 / 0 / 0 / 0 (total) | 11 unique | nf1r0f6 (bacterial biophotons) |
| OS1-6 | OSF | /v2/nodes/?filter[title]=T and filter[description]=T for T = ultraweak photon emission, ultra-weak photon emission, biophoton, autoluminescence, delayed luminescence, photon emission yeast | titles 0/1/4/0/0/0; descriptions 0/2/21/0/0/0 | titles/descriptions of all | none (OSF projects are hypothesis/theory write-ups: 9jwgs, 5wufe, 84vn9, d7jcr, d3en7; not read for data) |
| SH1-6 | SHARE | /api/v2/search/creativeworks/_search?q="T", size=100 | 28 / 38 / 173 / 14 / 97 / 0 | up to 100 titles each (regex-filtered) | Dryad nf1r0f6 re-found; rest articles |
| MD1-9 | Mendeley Data via DataCite | query=T AND prefix:10.17632 (same nine T) | 0 / 4 / 6 / 0 / 0 / 11 / 0 / 3 / 0 (meta.total) | 24 (sum of returned over the nine queries; unique records not counted; logged as 25 unique), titles | p9strsym2t (Mould2026data, known), 3f2ktvd2j2 |
| EP1 | Europe PMC | "ultraweak photon emission" AND (zenodo OR figshare OR dryad OR "data availability") | 30 | 30 | |
| EP2 | Europe PMC | "ultra-weak photon emission" AND (zenodo OR figshare OR dryad OR "data availability") | 50 | 50 | |
| EP3 | Europe PMC | (biophoton OR "biological autoluminescence") AND (zenodo OR figshare OR dryad OR osf.io) | 6 | 6 | |
| EP4 | Europe PMC | "photon emission" AND yeast AND (zenodo OR figshare OR dryad) | 15 | 15 | |
| EP5 | Europe PMC | "delayed luminescence" AND (zenodo OR figshare OR dryad) | 9 | 9 | |
| (EP1-5 pooled) | Europe PMC | 92 unique records; full-text XML fetched for 25 plausible primary papers (5 timed out and were not read: PMC6660117, PMC10505668, PMC12156245, PMC11946304, PMC12729612) | | 20 read for data statements | PMC8149683, PMC6562132, PMC6002245, PMC12720358 (see below) |

**Not found** (agent ds; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- Open dataset with photon time series together with a measured dissolved-oxygen, oxygen-uptake or respiration series: not found in 1,995 screened records (Zenodo Z3, Z11-Z38: 579; DataCite DC1-10: 607; Figshare FS1-9: 469 unique; Dryad DR1-9: 11 unique; SHARE SH1-6: 277, at most 100 per query; Mendeley Data MD1-9: 24; OSF OS1-6: 28; summed over queries and not de-duplicated, except Figshare and Dryad, which are unique counts). The only oxygen manipulation found is N2 versus air in Oros2018data (leaves).
- Open dataset of photon emission with an antioxidant dose series: not found in the same records; the nearest are Gallep (AgNO3 dose series, toxicant, delayed luminescence) and Mould (doxorubicin). Vahalova2020data includes ascorbate per the task description, not confirmed from its metadata.
- Open dataset with an explicit detector-only dark-count file: only a filename-level hint in Mould2026data ("empty dl 191224.csv"); not found elsewhere in the screened records (Z32 returned 0).
- Open yeast or other microbial batch-culture UPE dataset with OD/cell counts and oxygen manipulation other than Vahalova2020data: not found (Z19, Z30, Z37 each 0 or 4 records, none relevant; DC6 26 records, none relevant). Tessaro2018 (E. coli/Serratia) is the only other microbial PMT dataset, with a methods-level cell density and an H2O2 addition.
- Optical-filter (spectral band) datasets: only Oros2018data (FilterWheel files) found.
- OSF: not found in 28 screened OSF records (OS1-6) and 277 screened SHARE records (SH1-6); OSF projects found were theory write-ups (not opened).
- Not read: contents of any data file; the five Europe PMC full texts that timed out; README of Zenodo 21997100 (none exposed); Mould ReadMe .docx files (not downloaded).

### V3-a. Oxygen mass balance, kLa, qO2, and photon emission against oxygen (candidate a)

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Q1 | EuropePMC | `"ultraweak photon emission" AND (yeast OR Saccharomyces)` | 16 | 16 | Crowther2026 review read; not cited |
| Q2 | EuropePMC | `(autoluminescence OR "ultraweak photon" OR "biophoton" OR "low-level chemiluminescence") AND (oxygen OR respiration OR "oxygen consumption")` | 466 | 30 | none cited (Oros2018 excluded by brief) |
| Q3 | EuropePMC | `"kLa" AND "stirred" AND ("bench" OR "laboratory" OR "1 L") AND "oxygen transfer" AND "measurement"` | 122 | 25 | Machado2022 (others screened: Pillaca-Pullo2022, Ishimoto2026 - no 1-2 L yeast-relevant kLa/rpm/vvm table or not used) |
| Q4 | EuropePMC | `"oxygen uptake rate" AND Saccharomyces AND ("diauxic" OR "ethanol") AND ("specific oxygen uptake" OR qO2)` | 67 | 25 | none |
| Q5 | EuropePMC | `(yeast OR Saccharomyces) AND (chemiluminescence OR "photon emission" OR "ultraweak luminescence" OR "delayed luminescence") AND (respiration OR "respiratory-deficient" OR mitochondria)` | 6350 | 25 | none (Li 2024 DL paper noted, not read) |
| Q6 | EuropePMC | `"specific oxygen uptake rate" AND "Saccharomyces cerevisiae" AND (batch OR chemostat) AND (glucose AND ethanol)` | 37 | 25 | Moreno-Paz2022 read, not cited |
| Q7 | EuropePMC | `"Crabtree" AND "Saccharomyces cerevisiae" AND "oxygen consumption rate" AND "mmol" AND ("batch" AND "ethanol phase")` | 1 | 1 | none |
| Q8 | EuropePMC | `("oxygen transfer" OR "kLa") AND "dynamic method" AND ("lab-scale" OR "benchtop") AND "stirred tank" AND ("working volume" ) AND "yeast"` | 1 | 1 | none |
| Q9 | OpenAlex | `Quickenden Tilbury luminescence yeast respiratory deficient` | 16 | 15 | Bereta2021 read, not cited; Vahalova2021 is the dataset paper, not re-read |
| Q10 | OpenAlex | `ultraweak luminescence yeast oxygen consumption respiration inhibitors cyanide` | 0 | 0 | none |
| Q11 | OpenAlex | `Saccharomyces cerevisiae batch culture specific oxygen uptake rate glucose ethanol diauxic shift respiratory quotient` | 57 | 15 | none |
| Q12 | OpenAlex | `Crabtree effect Saccharomyces cerevisiae oxygen uptake rate chemostat critical dilution rate qO2` | 12 | 12 | vanDijken1993 |
| Q13 | OpenAlex | `kLa measurement dynamic gassing-out method laboratory stirred tank bioreactor 1 vvm agitation speed correlation` | 99 | 15 | none (Mohamed2009 downloaded, not cited) |
| Q14 | OpenAlex | `biophoton emission oxygen concentration nitrogen atmosphere cells culture photon counting hypoxia` | 3 | 3 | none |
| Q15 | Crossref | `Quickenden Tilbury growth dependence of luminescence from cultures of normal and respiratory-deficient Saccharomyces cerevisiae` | 283722 | 12 | Quickenden1983, Quickenden1985, Tilbury1992 |
| Q16 | Crossref | `Quickenden weak luminescence yeast oxygen dependence Saccharomyces cerevisiae` | 996307 | 12 | none new |
| Q17 | Crossref | `Postma Enzymic analysis of the Crabtree effect in glucose-limited chemostat cultures of Saccharomyces cerevisiae` | 203143 | 12 | Postma1989 identified; open copy not retrievable (PMC served a reCAPTCHA page, not bypassed); not used |
| Q18 | Crossref | `Verduyn Physiology of Saccharomyces cerevisiae in anaerobic glucose-limited chemostat cultures` | 1433364 | 12 | none |
| Q19 | EuropePMC | `("ultraweak photon emission" OR "ultra-weak photon emission" OR "spontaneous photon emission" OR "biophoton") AND (anoxia OR hypoxia OR hyperoxia OR "oxygen tension" OR "nitrogen atmosphere" OR "oxygen consumption") AND (cells OR culture OR tissue OR brain OR mitochondria)` | 67 | 30 | Tian2022 |
| Q20 | EuropePMC | `"autoluminescence" AND (yeast OR "Saccharomyces") AND (oxygen OR respiration OR glucose OR ethanol OR diauxic)` | 41 | 20 | none new |
| Q21 | EuropePMC | `("low-level chemiluminescence" OR "ultraweak chemiluminescence") AND ("oxygen uptake" OR "oxygen consumption" OR "respiration rate")` | 39 | 25 | none (Noll 1987 found, no abstract retrievable) |
| Q22 | EuropePMC | `"oxygen balance" AND "kLa" AND ("oxygen uptake rate" OR OUR) AND "Saccharomyces" AND batch AND "dissolved oxygen" AND (diauxic OR ethanol)` | 2 | 2 | Hanly2013 |
| Q23 | EuropePMC | `"Saccharomyces cerevisiae" AND "batch" AND ("oxygen uptake rate" OR "OUR") AND "diauxic shift" AND "ethanol" AND "off-gas"` | 21 | 21 | none |
| Q24 | EuropePMC | `("oxygen transfer rate" OR OTR) AND ("oxygen uptake rate" OR OUR) AND "dissolved oxygen" AND ("mass balance" OR "dC/dt") AND "kLa" AND yeast AND "stirred tank"` | 11 | 11 | none |
| Q25 | OpenAlex | `dissolved oxygen balance dC/dt = kLa (C* - C) - qO2 X oxygen uptake rate microbial culture stirred tank` | 6 | 6 | Finn1954 identified; download returned HTML (not PDF); not used |
| Q26 | OpenAlex | `Saccharomyces cerevisiae batch glucose then ethanol growth specific oxygen consumption rate mmol per gram per hour respiratory capacity diauxic` | 40 | 15 | none |
| Q27 | Crossref | `Nakamura Hiramatsu Ultra-weak photon emission from human hand: influence of temperature and oxygen concentration on emission` | 888305 | 12 | Nakamura2005 |
| Q28 | Crossref | `Laager Effects of Lac Operon activation, deletion of the Yhha gene, and the removal of oxygen on the ultra-weak photon emission of Escherichia coli` | 20374 | 12 | Laager2009 |
| Q29 | Crossref | `Kobayashi In vivo imaging of spontaneous ultraweak photon emission from a rat brain correlated with cerebral energy metabolism and oxidative stress` | 79829 | 12 | Kobayashi1999 found; no abstract retrievable; not used |
| Q30 | Crossref | `Rastogi Pospisil Spontaneous ultraweak photon emission imaging of oxidative metabolic processes in human skin: effect of molecular oxygen and antioxidant defense system` | 39401 | 12 | Rastogi2011 |
| Q31 | EuropePMC | `("dynamic method" OR "gassing-out" OR "dynamic gassing") AND "oxygen uptake rate" AND ("kLa" OR "volumetric mass transfer coefficient") AND "stirred" AND "yeast"  AND OPEN_ACCESS:Y` | 10 | 10 | Brueck2020, Sirirak2021 |
| Q32 | EuropePMC | `"Saccharomyces cerevisiae" AND "growth on ethanol" AND ("oxygen consumption" OR "oxygen uptake") AND (batch OR "post-diauxic") AND ("mmol" AND "g-1 h-1" OR "gDW")` | 28 | 25 | Hayakawa2018, Lahtvee2016 checked; no usable qO2 numbers; not cited |
| Q33 | EuropePMC | `"Saccharomyces cerevisiae" AND "oxygen uptake rate" AND "batch" AND "glucose phase" AND "ethanol phase" AND "qO2"` | 0 | 0 | none |

Note: OpenAlex and Crossref bibliographic queries return very large totals (relevance-ranked); "screened" is the number of titles inspected. Q31 had an added filter AND OPEN_ACCESS:Y.

**Not found** (agent a; N is the sum of the screened column over the queries named, not de-duplicated across queries):


- A published open source giving the oxygen balance with explicit OUR = qO2*X written out: not found in 52 screened records (Q3, Q24, Q25, Q31); the balance dC/dt = kLa(Cs - C) - OUR appears (C1) but qO2*X is my substitution. Fitzpatrick 2020 (MDPI) returned Access Denied to curl; Finn 1954 download returned HTML; neither used.
- kLa for a 750 mL Biostat A+ at 180 rpm, ~1 vvm: not found in 61 screened records (Q3, Q13, Q24, Q31). Closest values are in C2 (different vessels).
- Specific oxygen uptake rate (numbers) of S. cerevisiae in batch glucose growth and after the diauxic shift on ethanol: not found in 138 screened records (Q4, Q6, Q11, Q12, Q23, Q26, Q32, Q33); only chemostat qualitative statements (C4). Postma 1989 (AEM) is the likely primary source but PMC served a CAPTCHA page, so it was not read.
- Any paper measuring photon emission together with oxygen uptake rate or respiration rate in the same cells: not found in 146 screened records (Q1, Q2, Q5, Q19, Q20, Q21). Tian 2022 (C5) is the nearest (DL, not spontaneous emission).
- Graded pO2 (more than anaerobic vs aerobic vs hyperoxic) with photon counting in cultured cells: not found in 63 screened records (Q2, Q14, Q19). Only all-or-none or lowered-ambient-O2 contrasts (C6, C8-C10); the Prasad2011 and Oros2018 results were excluded by the brief.
- Quickenden & Tilbury 1983 full text: paywalled, not fetched. Kobayashi 1999 (rat brain) and Noll 1987 (microsomes; O2 uptake vs low-level chemiluminescence): located by Crossref but no abstract was retrievable from Europe PMC/Crossref, so no claim is made (Q21, Q29).
- Any source reporting a NEGATIVE dependence of photon emission on DO-probe reading: not searched for as a separate query; not stated in the 12 sources read. The literature found shows positive dependence on O2 availability (anaerobic abolishes emission); a negative correlation between emission and a DO reading is what C1's balance would produce if the probe reading tracks C* - OUR/kLa and emission tracks OUR (derivation from C1, not a literature claim).

### V3-B. Aerobic glucose batch: DO at glucose exhaustion, qO2, Sonnleitner-Käppeli, kLa with ethanol or antifoam

| ID | service | exact query | returned (hitCount) | screened | taken forward |
|---|---|---|---|---|---|
| Q1 | Europe PMC | `"dissolved oxygen" AND "diauxic shift" AND Saccharomyces AND batch AND ethanol AND "oxygen uptake"` | 10 | 10 | none |
| Q2 | Europe PMC | `Sonnleitner AND Kappeli AND "bottleneck" AND Saccharomyces` | 2 | 2 | screened (Vieira 2013 not used; Postma 1989 via Q21) |
| Q3 | Europe PMC | `"overflow metabolism" AND "respiratory capacity" AND "specific oxygen uptake rate" AND Saccharomyces cerevisiae` | 2 | 2 | Larsson1993 (abstract) |
| Q4 | Europe PMC | `"volumetric mass transfer coefficient" AND ethanol AND antifoam AND "kLa"` | 9 | 9 | none (Ishimoto 2026 etc. not relevant to yeast/ethanol) |
| Q5 | Europe PMC | `"dissolved oxygen" AND ("DO spike" OR "DO peak") AND (glucose exhaustion OR "glucose depletion") AND Saccharomyces cerevisiae` | 16 | 16 | none |
| Q6 | Europe PMC | `Saccharomyces cerevisiae batch "ethanol" "dissolved oxygen" profile "diauxic" "oxygen uptake rate" "carbon dioxide evolution rate" bioreactor` | 0 | 0 | - |
| Q8 | Europe PMC | `("oxygen transfer" OR "kLa") AND ethanol AND ("polypropylene glycol" OR antifoam) AND yeast` | 122 | 25 | none |
| Q9 | Europe PMC | `"mass transfer coefficient" AND "antifoam" AND "stirred tank" AND "oxygen"` | 45 | 25 | none |
| Q10 | OpenAlex | `Sonnleitner Kappeli growth of Saccharomyces cerevisiae is controlled by its limited respiratory capacity` | 145 | 10 | Mazzoleni2015; Frick2005 read, no O2 data, not used |
| Q11 | OpenAlex | `antifoam effect on oxygen mass transfer kLa fermentation` | 260 | 15 | Routledge2012 |
| Q12 | OpenAlex | `Growth of Saccharomyces cerevisiae is controlled by its limited respiratory capacity: Formulation and verification of a hypothesis` | 1192 | 10 | Sonnleitner1986 (closed) |
| Q13 | Europe PMC | `TITLE:"limited respiratory capacity" AND Saccharomyces` | 1 | 1 | Sonnleitner1986 abstract |
| Q14 | OpenAlex | `dissolved oxygen spike glucose depletion baker's yeast fed-batch control batch ethanol phase dissolved oxygen` | 151 | 15 | none |
| Q15 | Europe PMC | `Saccharomyces cerevisiae batch culture glucose ethanol "dissolved oxygen" "specific oxygen uptake rate" "diauxic" bioreactor stirred` | 0 | 0 | - |
| Q16 | Europe PMC | `Vemuri AND "overflow metabolism" AND NADH AND "Saccharomyces cerevisiae" AND Crabtree` | 7 | 7 | Vemuri2007 (abstract) |
| Q17 | Europe PMC | `"respiro-fermentative" AND "batch" AND "dissolved oxygen" AND "ethanol" AND "Saccharomyces cerevisiae" AND (qO2 OR "oxygen uptake rate") AND "diauxic"` | 7 | 7 | Verhagen2025 found via Q17; others none |
| Q18 | Europe PMC | `"dissolved oxygen" AND "increase" AND "glucose" AND "exhaustion" AND "yeast" AND "batch" AND "ethanol consumption"` | 16 | 15 | none; Valencia-Velasquez2025 read, no DO-trace text |
| Q19 | Europe PMC | `("kLa" OR "oxygen transfer") AND "ethanol" AND "bubble" AND ("surface tension" OR coalescence) AND (yeast OR Saccharomyces)` | 31 | 15 | none |
| Q20 | Europe PMC | `"oxygen transfer coefficient" AND "yeast" AND "ethanol concentration" AND "kLa" AND fermentation AND Saccharomyces` | 7 | 7 | none |
| Q21 | Europe PMC | `"pyruvate decarboxylase" AND "respiratory capacity" AND chemostat AND "qO2" AND Saccharomyces` | 7 | 7 | Postma1989, vanHoek1998 (abstracts) |
| Q22 | OpenAlex (filter is_oa:true) | `batch Saccharomyces cerevisiae CEN.PK113-7D specific oxygen uptake rate glucose phase ethanol phase respiratory quotient` | 51 | 15 | Xia2022 |
| Q23 | OpenAlex (filter is_oa:true) | `Crabtree effect specific oxygen uptake rate qO2 maximal respiratory capacity yeast glucose excess batch` | 8 | 8 | none |
| Q24 | OpenAlex (filter is_oa:true) | `dissolved oxygen concentration rise glucose depletion yeast batch fermentation ethanol consumption diauxic shift bioreactor` | 115 | 15 | none |
| Q25 | OpenAlex (filter is_oa:true) | `ethanol effect on oxygen mass transfer coefficient kLa aqueous solution bubble coalescence` | 134 | 15 | Alkhwarizmi2009 (Jasim); bej.2022.108505 (ethanol, syngas) blocked 403, not read |
| Q7 | Europe PMC | `"qO2" AND "Crabtree" AND "batch" AND "Saccharomyces cerevisiae" AND "specific oxygen uptake rate" AND "mmol"` | API error (HTML returned), not retried verbatim | 0 | - |

Also run (lookups, not searches): Europe PMC DOI lookups for PMCIDs; Crossref per-DOI records; Crossref bibliographic search for the Jasim bubble-column paper (3 rows; no match, so no Crossref DOI exists for it). Read but not cited (no usable claim found by keyword grep): Frick2005, Minden2023, Bisschops2015, Fu2014, Sarikaya2025 (not S. cerevisiae), ValenciaVelasquez2025 (a DO trace is plotted in Fig. 3M but the text does not describe it); their directories are in the scratch tree.

**Not found** (agent B; N is the sum of the screened column over the queries named, not de-duplicated across queries):

- A full DO trace of an aerobic glucose batch with conditions (rise at glucose exhaustion, second fall on ethanol): not found in 78 screened records (Q1, Q5, Q14, Q17, Q18, Q24). Only the methods statement in Verhagen2025.
- Batch (high-glucose) specific qO2 in mmol/g/h with strain and medium in an open full text: not found in 25 screened records (Q3, Q15, Q22, Q23). Only chemostat values from abstracts.
- Open full text of Sonnleitner and Käppeli 1986: not found in 11 screened records (Q12, Q13); qO2max, Ks and yields not read.
- An open successor implementing the bottleneck model with explicit dissolved oxygen: not found in 40 screened records (Q10, Q14, Q18).
- kLa effect of ethanol or PPG in bubble-aerated stirred yeast vessels with numbers: not found in 111 screened records (Q4, Q8, Q9, Q11, Q19, Q20, Q25). 10.1016/j.bej.2022.108505 returned HTTP 403 and was not read.
- A documented explanation of a DO rise during exponential growth at constant gas flow and stirring: not found in 61 screened records (Q5, Q18, Q24, Q25).
- Q7 returned an HTML error page and is counted as 0 screened.

## V4. Source check for ledger rows C02, C38 and C41 (2026-12-25)

Lookups of papers already in the ledger; no new sources were sought.

| ID | Source | Query | Returned | Outcome |
|---|---|---|---:|---|
| L1 | paper-search (Europe PMC, OpenAlex, Crossref; cap 8) | `10.1016/j.jphotobiol.2026.113585` | 1 | Mould2026 abstract read: doxorubicin raised emission in MCF10A cells |
| L2 | paper-search (Europe PMC, cap 4; OpenAlex, cap 4) | `Excited singlet molecular O2 is generated enzymatically from excited carbonyls in the dark` | 4; 4 | Mano2014 record only |

The open PDFs of Mano2014 and Mould2026 did not open to a scripted request in this check. The Mano2014 locator added to C02 therefore rests on the reading already recorded for C06.

## V5. Source check for collective locators (2026-12-25)

Lookups of papers already in the ledger; no new sources were sought.

| ID | Source | Query | Returned | Outcome |
|---|---|---|---:|---|
| L3 | paper-search (Europe PMC, DOI lookup) | `10.1111/j.1432-1033.1981.tb05640.x` | 1 | Cadenas1981hep abstract read |
| L4 | paper-search (DOI record) | `10.1042/bj1980645` | 1 | Cadenas1981brain abstract read |
| L5 | paper-search (Europe PMC, DOI lookup) | `10.1042/bj1840149` | 1 | Lloyd1979 abstract read |
| L6 | paper-search (DOI record) | `10.1016/j.jphotobiol.2026.113585` | 1 | Mould2026 abstract read |
| L7 | paper-search (NASA ADS, cap 5) | `Organ chemiluminescence: noninvasive assay for oxidative radical reactions` | 1 | Boveris1980 abstract read |
| L8 | paper-search (DOI records) | Watanabe1993, Salvador1995, Antunes1996 | 1 each | records only, no abstract |

Open PDFs read in part: Dlask2019, Kobayashi2014 and Oros2018 (detectors and dark counts, C33, C47 and C50). Bereta2021, Burgos2017 and Vahalova2021 did not open to a scripted request. Locators for those three, for the three papers of L8 and for the six models of C22 rest on readings already recorded in this ledger and in `review/prior-work.md`.
