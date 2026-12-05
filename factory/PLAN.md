# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S387 attitudes upkeep: S384's leftovers (upkeep lane, #101)
Sketched 2026-12-05 08:20 UTC by Deputy Paper. Builder Codex, reviewer Claude. Upkeep: exempt from the size rule; no spec-check (upkeep). Protects: guard (1), polish (2 to 4).
1. The offline gate (`tests/offline_s384.py`) refuses a protocol-relative URL (`//host/a`) and the other remote forms the S384 r2 review lists, each shown red by a fixture; the runtime route guard stays. F-SAF-2.
2. With no enabled role matching an item's kind, the worklist says under its heading that enabling a matching role shows the row. F-WRK-2.
3. A row a person has taken stays visible as theirs while their claim holds, even after the matching role is disabled (or, if that needs a C1 change, the limit is written under W6.2 instead: BLOCKED is not needed for that choice). F-WRK-3.
4. R2.1 (the first enabled role of a kind takes the owner's demo claim, a foreign capability's role included) is either fixed by picking attitudes' own role or recorded in design/TECHNICAL.md known limits with an id. Fixes #101 when 1 to 4 hold.
- Touches: tests/ (offline gate), ui-src/src (page, tests), ui/, design/TECHNICAL.md (known limits). Interfaces: none change.
- Leaves out: rating's and ranking's worklist claim wiring (Door C, later).

## Done

## Deputy decisions

- 2026-12-05 (Deputy Scissors) S384: sketched as a design-first slice under the size rule, on a Sonnet survey instead of a full spec-check (no Codex confirm). Undo: cheap (docs, kit, tests).

- 2026-12-03 (Deputy Scissors/Rock, rung 1) S311.1: accepted risk: if a reload fails after a successful load, the previous graph can stay visible beside the error (two events together). Record in design/TECHNICAL 6 known limits after the report. Undo: clear the graph on a failed reload.

- 2026-12-03 (Deputy Paper, S304 sketch, spec-check findings 1-2): a live refresh keeps the draft value the owner is editing, and Confirm stores what is shown (F-AGT-2 wins over F-SHW-2's live update for a field in edit); the attitudes page honours `?space=` and `#drafts` as rating's link names. Undo: cheap (page only).

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
