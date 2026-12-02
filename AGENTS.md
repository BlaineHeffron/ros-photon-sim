# ROS Photon Sim

Kinetic simulation of ultraweak photon emission from reactive oxygen species chemistry, tested against open data.

## Minimize code

Ship the feature with the fewest lines. Do not add parallel scopes, policy layers, wrappers, or helpers unless an existing path cannot do the job. Prefer deleting and reusing over extending. Extra code is extra bugs and extra maintenance.

## Scientific boundaries

- Treat the simulator as a hypothesis, not empirical evidence.
- Write predictions down before fitting; keep fitted and held-out data separate and say which is which.
- Label every parameter and assumption established, supported, contested, speculative, or unsupported, with its source.
- Never retrofit literature to justify existing code or describe an implementation choice as literature-derived without citation-level support.
- Never invent bibliographic metadata, results, sample sizes, mechanisms, or quotations.
- Make no claims about signalling, coherence, or diagnostics.

## Repository gotchas

- Third-party datasets keep their licence and DOI next to the files; do not commit data whose licence forbids redistribution.
- Do not contact anyone, publish material, or mutate external systems without explicit authorization.
