# ROS Photon Sim

Kinetic simulation of ultraweak photon emission from reactive oxygen species chemistry, tested against open data.

## Minimize code

Ship each feature in the fewest lines: reuse or delete existing paths before adding scopes, policy layers, wrappers, or helpers.

## Scientific boundaries

- The simulator is a hypothesis, not empirical evidence.
- Write predictions down before fitting; keep fitted and held-out data separate and say which is which.
- Label every parameter and assumption established, supported, contested, speculative, or unsupported, with its source (as in `evidence/claim-ledger.csv`).
- Call an implementation choice literature-derived only with citation-level support; never retrofit literature to justify existing code.
- Never invent bibliographic metadata, results, sample sizes, mechanisms, or quotations.
- Make no claims about signalling, coherence, or diagnostics.

## Data and external actions

- Raw datasets (`data/`) and paper full texts (`papers/`) stay out of git; record each dataset's licence, DOI and checksums in `data/README.md`. Commit no data whose licence forbids redistribution.
- Contact no one, publish nothing, and change no external system without explicit authorization.

## Domain context

- The ROS-origin hypothesis is the one under test. Proton-motive force and ATP come later, and only if useful; the current data cannot test them (`docs/model-spec.md` Section 8).
- Simulated outputs use exactly the binning of the data (`docs/model-spec.md` Section 5.5).
- An approximation is allowed if its error is controllable and well below measurable resolution. Keep the exact version as the test oracle. Also optimise for speed. The spec's limits on where it may be used (A2.13 to A2.16) hold.
- A claim is publishable only if, in order: the ROS model is faithful enough to test the hypothesis, the data are robust enough, the systematics are calibrated, and the result merits a journal. <!-- TODO(operator): confirm the four gates and their order -->
- Literature work uses local files and command-line search, not a reference manager. <!-- TODO(operator): confirm; evidence/search-log.md also records paper-search -->
- Rust, MIT licence. Long compute is low priority and goes to cloud sessions.
