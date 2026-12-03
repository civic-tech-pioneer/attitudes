# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S315 attitudes upkeep (#80, #79, #81, #75)
Upkeep lane; exempt from the size rule. Builder Codex, reviewer Claude. `deputy compares` (#79, #81 change the kit table and the inside view).
1. #80 (core): every requirement id of `design/FUNCTIONAL` that has behaviour is named by the test that checks it; each id with no behaviour behind it is listed in the PR body with why. Fixes #80.
2. #79 (polish): the kit `AttitudeTable` takes its first heading from its caller; the attitudes page keeps "Subject", a caller may pass another. Fixes #79.
3. #81 (polish): node ids in the inside view wrap only at token boundaries (or are truncated with the full id on hover), at 375 and 1280 px. Fixes #81.
4. #75 (polish): the S308 accepted risk (a linked-space history call that throws falls back to the default) has its one line in `design/TECHNICAL` 10. Fixes #75.
Touches: `ui-src/` (kit table, inside view), tests, `design/TECHNICAL.md`. No interface with another project changes.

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
