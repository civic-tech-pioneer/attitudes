# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S344 attitudes upkeep: requirement pins and the ComputeNet parity issues (upkeep lane)
Sketched 2026-12-04 10:25 UTC by Deputy Paper. Builder Codex (rule 3: S342 Claude, S343 Codex; Codex builds two in three), reviewer Claude. Upkeep lane; exempt from the size rule. spec-check: spec-lint only at f04f859 (PASS, warnings only).
Outcomes are each issue's check:
1. #80 (core): a test names each design/FUNCTIONAL id it checks; the PR lists each id with no behaviour behind it.
2. #47, #48, #49, #50, #51, #52 (ui-parity, opened 2026-12-02): main already has `InsideView` with selection and flows, `AggregateValue`, `Legend` and the owner list sorted by author, so several may be done. For each: check its "Done" line on main; close it with the commit that did it, or build what is left (a selected node shows its value under the lens and the attitudes behind it, F-SHW-3, F-AGG-3; an arriving attitude enters its node and the value animates, none under reduced motion, F-SHW-2, F-SHW-6).
- Touches: ui-kit/, ui-src/ + ui/, tests/; logic/ only where a read lacks a field the page needs (additive). Interfaces: C1 `attitudes.wit` unchanged.
- Leaves out: #53 (needs a FUNCTIONAL rule first).
- `deputy compares` the inside view with a node selected at 375 and 1280, light and dark, against ComputeNet's inspector (`../computenet/inspect/ui`).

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
