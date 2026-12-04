# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S329 attitudes: retract your own attitude from the page, and open the page on one attitude
Sketched 2026-12-04 04:00 UTC by Deputy Scissors. Builder Codex (rule 3), reviewer Claude. Issues: #85 (core). Unblocks ranking #41 and deliberation #27, which link here to retract.
1. On the Attitudes page, beside each of the person's own attitudes (any kind, self voice and their agents' drafts), a retract control removes it; the aggregates and every consumer's view forget it on the next change event. F-ATT-2, F-APP-4. Fixes #85.
2. Another mod's page can send the person to the Attitudes page opened on one attitude (subject and kind), scrolled to it and highlighted, with its retract control in reach; an unknown or retracted target says so in one line. F-APP-4.
3. Retract stays the person's act on this page: no other mod gains a way to retract the person's self voice (the C1 voice check is unchanged).
- Touches: ui-src/ (page, tests), ui/ (rebuilt), logic only if retract lacks a page call. Interfaces: the link target is a new, documented page address (query or hash) in design/TECHNICAL.md that consumers build; C1 records stay as on main. The kit copy (ui-src/src/kit/) is unchanged, so consumers' kit-sync stays green.
- If the link needs host routing beyond what `?space=` already passes, stop and say so in BLOCKED (that part is watane's).
- Security boundary (design/TECHNICAL.md 10): the voice check is untouched; the foreman runs the adversary on the retract path.
- `deputy compares` the attitudes list with retract controls and the opened-on-one-attitude view at 375 and 1280, light and dark, against the S315 shots.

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
