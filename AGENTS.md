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
