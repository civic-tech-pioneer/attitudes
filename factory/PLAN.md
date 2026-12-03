# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S304: upkeep: drafts survive live refresh; rating's link opens the right space (attitudes#63, #64, #26) (builder Codex)

Upkeep; exempt from the size rule. One PR, `Fixes #n` per issue it closes; an item left open gets a one-line reason in the PR body. spec-check e688db9 (Sonnet, no Codex confirm; local report): no conflict above medium; findings 1 and 2 are settled by the decisions below, written into the specs in this slice.
- Core first, #63 (F-AGT-2): a host `changed` event never changes a draft value the owner is editing, and Confirm stores exactly what the page shows. The review's red test `regress_s293_draft_edit_survives_changed_event` goes in first. If the draft itself changed underneath (declined, confirmed or replaced elsewhere), the page says so beside the edit instead of silently swapping it.
- #64: the page opens on the space `?space=<space>` names (when the owner has it) and, with `#drafts`, on its pending drafts; an unknown space falls back to the default with a plain note. Rating's link (rating TECHNICAL 7 N6) then lands where it promises.
- #26: each remaining item fixed or closed with why.
- Write the two new rules into design/FUNCTIONAL.md (next to F-AGT-3 and F-SHW-2) and the TECHNICAL lines that realise them (6 Live, the page section), with `Realises:` lines for F-AGT-2, F-AGT-3 and F-SHW-2 (spec-check finding 4).
Outcomes (user-sim, real host): (1) the owner types into a draft's value, an agent's attitude arrives, the typed value stays and Confirm stores it; (2) rating's "confirm drafts" link opens attitudes on that space with the drafts in view; (3) #26's items each hold or are closed with why.
Touches: attitudes only: `ui-src/`, `ui/` (rebuilt), `design/FUNCTIONAL.md`, `design/TECHNICAL.md`, `tests/`, `factory/tasks/`. Interfaces: none changed (the URL form is rating's link, already shipped).
`deputy compares`: the drafts card during an edit and after a refresh, at 1280 and 375 px, light and dark, against the showcase canvas.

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
