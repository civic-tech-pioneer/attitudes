# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S340 attitudes upkeep: S329 polish, the owner list's names and limits, older page polish (upkeep lane)
Sketched 2026-12-04 08:40 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule). Builder Claude (rule 3: S337 and S339 are Codex), reviewer Codex. Issues: #88 first, then #81, #80, #79, #75 (the build team closes any already fixed on main with the commit that fixed it).
1. #88: each item as listed in the issue, with its red test where the review gave one: the linked card's highlight ring stays in view; TECHNICAL's History limit says what is true; the card value states its base; two own attitudes of look-alike kinds get distinct Retract names (R5.1); the author-line gap; P2.4, P2.5, P3.1 to P3.3. Fixes #88.
2. #81, #79, #75 polish and #80 (core: a test names each FUNCTIONAL id it checks; ids with no behaviour are listed in the PR body), each by its own check. Fixes each, or `Refs` where an id stays unbuilt.
- Touches: ui-src/ (page, kit, tests), ui/ (rebuilt), design/TECHNICAL.md (limits text), tests/fixtures/consumer/wit (sync). Interfaces: none change; the kit's public props stay as on main (other mods copy the kit: kit-sync must stay green there).
- `deputy compares` the owner list at 375 and 1280, light and dark, against S329's merged page: only the listed fixes may differ.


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
