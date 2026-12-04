# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S353 attitudes upkeep: the S344 pins made real (#93) (upkeep lane)
Sketched 2026-12-04 13:02 UTC by Deputy Rock. Builder Claude (rule 3: S350 Codex, S352 Codex), reviewer Codex. Upkeep lane; exempt from the size rule.
Outcomes are the issue's checks:
1. #93 P1.1: the F-AGG-1 assertion in `ui-src/src/inside.test.ts` fails when its rule breaks (a mutant shows it red first).
2. #93 P1.2: each id the review names as only partly pinned (F-APP-3, F-APP-5, F-AGG-4, F-SHW-4, F-APP-2) is marked `part` with what is missing, or its missing check is added; F-AGG-2's assertion is named.
3. #93 P1.3: a page test fails when App.tsx stops feeding previous values back (#48 glide; the review's mutant at App.tsx:108).
4. #93 P1.4 and later: each item done, or listed in the PR with why.
- Touches: `ui-src/src/` tests, `logic/` tests only where an id's check is added. No behaviour change, no interface change. Fixes #93 only when every item is done; else `Refs #93`.
- No page change: no deputy compare.

## Done

## Deputy decisions

- 2026-12-03 (Deputy Scissors/Rock, rung 1) S311.1: accepted risk: if a reload fails after a successful load, the previous graph can stay visible beside the error (two events together). Record in design/TECHNICAL 6 known limits after the report. Undo: clear the graph on a failed reload.

- 2026-12-03 (Deputy Paper, S304 sketch, spec-check findings 1-2): a live refresh keeps the draft value the owner is editing, and Confirm stores what is shown (F-AGT-2 wins over F-SHW-2's live update for a field in edit); the attitudes page honours `?space=` and `#drafts` as rating's link names. Undo: cheap (page only).

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
