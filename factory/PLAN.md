# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S293: upkeep: the owner page after S290 (attitudes#58, #59, #60, #57, #26, #13) (builder Codex)

Upkeep; exempt from the size rule. One PR, `Fixes #n` per issue it closes; an item left open gets a one-line reason in the PR body.
- Guard first: #58 a failed `api.roles` call is shown as an error and never locks the page; write the deputy's accepted A2.1 and A2.2 into design/TECHNICAL.md section 10 next to R4.2.
- #59 a file that is not a cassette says so in plain words (the review's red test).
- #60 the S290 r2 polish (pin three lines with the review's tests, `displayError` details, #26's accounting).
- #57 bump Playwright so the gate runs on ubuntu-latest again (main's template pins ubuntu-24.04 only for Playwright 1.56).
- #26 and #13: each remaining item fixed or closed with why: focus after a busy button, the native file button, check.sh's `rm -rf ui-src/node_modules`, ids and hex, status after Approve, Withdraw, Enable role and Mark as demo.
Outcomes: each issue's check holds on the real host and in the page tests; the gate runs on ubuntu-latest.
Touches: attitudes only: `ui-src/`, `ui/` (rebuilt), `.github/workflows/` (the runner line only), `check.sh`, `design/TECHNICAL.md` 10, `tests/`, `factory/tasks/`. Interfaces: none changed.


## Done

## Deputy decisions

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
