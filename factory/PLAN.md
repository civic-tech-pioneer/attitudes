# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S240: aggregates on the attitudes store: the attitudes-agg crate, its recompute engine and oracle (Initiative part: collective-stack / P1, second part)

Sketched 2026-12-01 10:25 UTC by Deputy Paper. Builder codex by rule 3 (last two: S238 claude, S239 codex), reviewer claude. Main line: P1's second part after S236 (merged #2); rating P2 needs the Aggregate contract (D1). spec-check not run: attitudes TECHNICAL 4 was traced by the decomposer and reviewed in S236's three rounds. The ledger rows are the ones copied into S236 (DONE.md), at 9cbb21d: P1, D1, C1.

Outcomes (from S236's split: outcome 3 and the oracle half of 4):
1. The `attitudes-agg` crate computes an aggregate as a pure, versioned function of the attitudes it reads (`current`), with lenses as parameters (voices people/agents/both, basis opinion/assessment/both, weights) and worklists as aggregates (TECHNICAL 4).
2. A DAG between aggregates of one capability; a cycle among aggregates is refused.
3. The recompute engine is the oracle: a test runs any engine against it on seeded random logs, and CI runs it; a consumer can run it on its own engine (C1's oracle test), and design/ says how.
4. A fixture capability mod carries a checked copy of the crate (ledger C1, copied source), reads `current` through C1 on the real host and shows one aggregate and one worklist that change when an attitude is stated.
5. First, the S236 review's guards that the lens and roles slices rely on: Fixes #6 (basis on the confirm card), #7 (TECHNICAL 7 on MCP agents), #9 (validate_voice pins), #14 (boundaries in config.toml).

Touches: a new crate `attitudes-agg/`, a fixture mod under tests, `design/TECHNICAL.md` 4 and 7, `ui-src/` (the draft card only), `logic/src/lib.rs` (voice tests only), `factory/config.toml`. Interfaces: the Aggregate contract (C1's part, TECHNICAL 4): public, build it as written; a change to C1 goes back to the deputy.
Constraints: no fakes; recorded cassettes, roles and the UI kit stay for the next P1 part (outcome 5).

## Sketched

### Routed from decompose (ledger watane-mods 9cbb21d, the human: "Yes, fix and route"), 2026-12-01
- S236 merges only with `basis` (F-ATT-5) in `state`/`draft`, store and C1, and the caller-voice rule in TECHNICAL 7 (sent to the build team 09:42, before review r3). `changed` is bare on the branch.
- Caller voice binds C1 to C4: the capability derives the voice from the host caller identity; `self` only from its own page; other mods and MCP agents state in their own agent voice or as a draft confirmed on the attitudes page; creator-only calls only from its own page. Into TECHNICAL of attitudes (S236), rating, ranking, deliberation, each with an adversary pass when built.
- Triage lens question (owner triage, TECHNICAL 2) settled before P5 is handed out: re-bridge per lens, or an app-derived value class voice lenses do not filter (an attitudes change).
- Ready: P12 (agentic-harness mock harness mod, passes C5 conformance beside the kernel); P6 deliberation (ST6) once P1 and P11 are done; P11 watane ready; P4 ranking builds on P3 only.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

## Waiting on the human

## Friction

## Suite time
