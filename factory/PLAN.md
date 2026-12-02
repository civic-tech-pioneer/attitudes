# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S290: upkeep: replay grant guard, read cost, draft basis, page polish (attitudes#42, #35, #6, #43, #46, #25, #26, #13)

Sketched 2026-12-02 ~19:10 UTC by Deputy Paper. Upkeep lane (attitudes has no slice in flight); exempt from the size rule. Builder codex (rule 3: S288 codex, S289 claude), reviewer claude.
Outcomes (each issue's check; the PR body lists `Fixes #<n>`, or the team closes an issue already fixed on main with its commit; S282 may already have fixed #35):
1. #42 (guard, first): a test fails when capability replay writes without the write grant.
2. #35 (core): reading one subject costs fuel independent of how many spaces and attitudes the store holds (a test with a large store shows it), or the issue is closed with S282's commit.
3. #6 (core): the confirm page shows each draft's basis (opinion or assessment).
4. #43, #46, #25 (polish, tests and TECHNICAL 10 wording): one grant helper; the tests each issue names pin what it says.
5. #26, #13 (polish, page): the items each issue lists, in Drift as S262 left it; `ui/` rebuilt, never hand-edited.
Touches: `logic/` (replay, reads, the grant helper), `ui-src/`, `ui/` (rebuilt), `ui-kit/` only if #26 needs it, `tests/`, `design/TECHNICAL.md` 10. Interfaces: C1 unchanged (its names and semantics stay; consumers rating, ranking, deliberation and triage build against it). `deputy compares` the page changes against the Drift design.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
