# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S394 attitudes: approve what a mod asked for in one click, and S387 polish (upkeep lane; #105, #104)
Sketched 2026-12-05 11:40 UTC by Deputy Rock. Builder Claude (rule 3: S392, S393 Codex), reviewer Codex. Upkeep: exempt from the size rule; no spec-check (no requirement changes). Protects: core (1), polish (2, 3).
1. core: on the Attitudes page, a mod's request can be granted in one click: "Approve all requested" grants exactly the kinds that mod requested and no other; the per-kind boxes stay for a partial grant; nothing is granted before the click. Seen by the human on 2026-12-05: local/deliberation's 16 kinds took 16 ticks (#105).
2. polish: the worklist guidance has its test; the old "Enter an item ID" line hides when the hint shows, and the hint shows only when a listed role's item kind matches the typed id; the offline scanner test asserts "remote reference" in stderr (#104 P1.1 to P1.3).
3. polish: design/TECHNICAL.md: the offline heuristic note moves to section 10 beside F-SAF, without the false "aborts every non-local request" (WebSockets); R2.1 gets a unique id citing W6.4; the accepted R1.1 (static scan shapes) and R1.2 (WebSocket not checked by the runtime replay) are recorded there, or R1.2 fixed cheaply with page.on('websocket') (#104 P1.4, P1.5).
- Touches: ui-src/src (App, the grant view, tests), ui/ (built), tests/ (offline scanner test, role mock), design/TECHNICAL.md. Not the shared kit's files, so the kit copies in other projects stay in sync. Interfaces: none change (the grant is the existing call, once per kind or in one batch of the same calls). Fixes #105, #104.
- `deputy compares` the Attitudes approval view at 375 and 1280 px against main.


## Done

## Deputy decisions
- 2026-12-05 Paper, S387: accepted R1.1 (static offline scan misses more URL shapes; same class as S384 R2.2) and R1.2 (runtime replay does not see WebSockets; attacker outside the threat model; nothing ships); user-sim rejection rested on R1.1; merged; polish #104.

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
