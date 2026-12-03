# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S308: attitudes upkeep, the S304 follow-ups (#67 to #72)

Sketched 2026-12-03 05:30 UTC by Deputy Scissors. Upkeep lane, exempt from the size rule (no story is ready on the ledger). Builder claude (rule 3: S306 and S307 are Codex), reviewer codex. spec-check: not rerun (one TECHNICAL 10 line, no rule changes).
Issues, docs and correctness first: #71 (record the accepted stale-refresh race in design/TECHNICAL.md 10 beside "a host call that never returns"), #70 (a card from the old space stays after a Load of another space; after each Confirm focus jumps to the top: focus the next draft or the drafts heading), #67 (Drop on a card flagged "handled elsewhere" clears the stale card), #68 (focus stays on the button while Confirm or a role toggle runs: aria-disabled with a handler guard), #69 (a linked space with no drafts and no history says so in a note), #72 (the draft header shows the role's name; the voice id goes behind Technical details).
Outcomes (user-sim, on the real programs):
1. Confirming three drafts one after another never sends the page back to the top, and keyboard focus is never on the page body while an action runs (#70, #68).
2. Loading another space, or dropping a card flagged "handled elsewhere", leaves no card from before in the list (#70, #67).
3. A mistyped `?space=` link shows a note that the space has nothing in it (#69); the draft header names the role, with the voice id under Technical details (#72).
4. TECHNICAL 10 holds the A3.1 line (#71). The PR body lists `Fixes #n` per issue closed.
Touches: `ui-src/`, `ui/` (built), `design/TECHNICAL.md` 10, `tests/`, `factory/tasks/`. Interfaces: none (C1 unchanged).
Constraints: no edits outside attitudes; the S304 refresh rule holds (a background refresh waits for the foreground one; no new refresh state). `deputy compares`: the drafts card (header, focus after Confirm) in light and dark at 1280 and 375 px against Drift.

## Sketched

## Done

## Deputy decisions

- 2026-12-03 (Deputy Paper, S304 sketch, spec-check findings 1-2): a live refresh keeps the draft value the owner is editing, and Confirm stores what is shown (F-AGT-2 wins over F-SHW-2's live update for a field in edit); the attitudes page honours `?space=` and `#drafts` as rating's link names. Undo: cheap (page only).

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
