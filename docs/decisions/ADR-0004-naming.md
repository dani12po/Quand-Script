# ADR-0004 — Naming: Quand vs Quad Script

Status: **PROPOSED — awaiting owner approval. No rename is performed by this ADR.**

## Context
- The product is called "Quad Script" by the owner (working folder `QUAD SCRIPT`, latest audit pack titled Quad Script).
- The entire current technical identity is Quand: package/binary `quand` (`Cargo.toml`), `crates/quand/`, CLI `quand version/check/run`, extension `.quand`, all docs/prompts.
- Applicable V00/V2 rules: do not rename the project/CLI; the new audit pack (P00) requests a naming ADR first, then migration only after approval. Both rules meet in this ADR.

## Options
- (A) Keep Quand at every layer (product name = technical name). Zero migration cost. Weakness: the product name in owner materials ("Quad Script") differs from the technical name.
- (B) Full rename to Quad Script: package `quad-script`(?), binary/CLI `quad`, folder `crates/quad`, extension `.quad`(?), docs/CI/tests migrated atomically. The CLI name and extension are separate decisions within it and affect compatibility (existing `.quand` scripts must remain openable or be migrated).
- (C) Product name Quad Script, technical name remains Quand/`.quand`/`quand` (display name ≠ identifier). Low cost; confusion risk remains but is documented.

## Recommendation (agent proposal, not a decision)
(C) in the short term, with the final (A) vs (B) decision by the owner, including three mandatory sub-decisions: (1) CLI name + transition alias, (2) file extension + support for legacy files, (3) package/folder name. If (B) is chosen: one atomic migration commit + CLI alias `quand` for one minor version + continuing to accept `.quand` and `.quad`.

## Consequences
- Until this ADR is approved: the technical name remains Quand (no code changes from this ADR).
- If (B): an identity breaking change; all docs/prompts/CI/tests follow; existing release tags continue to point at the old name.

## Rejected alternatives
- Silent mass rename (prohibited by packs P00 and V00).
- Leaving two names without an ADR (source of repeated documentation mismatches, a P0 audit finding).
