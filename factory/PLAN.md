# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S384 attitudes: the worklist pattern, taken in place, and offline (main line, #97)
Sketched 2026-12-05 06:15 UTC by Deputy Scissors. Builder Codex, reviewer Claude. spec-check: Sonnet survey at 07a22c7 (no Codex confirm): no contradiction; gaps are that F-WRK-2 has no mechanism, SHW-5 has no placement rule, and attitudes owns no worklist (each capability does, via C2/C3 `worklist(scale, lens, taker?)`). Smaller than 1,500 lines on purpose: it settles the shared pattern before rating and ranking wire it.
1. design/TECHNICAL.md gains a worklist section: a capability's worklist is always visible on its page and an item is taken in place by a C1 `claim`; a person and a role read the same list for the same space and lens (the `taker` argument only marks what that taker may take or has claimed, it never reorders or hides another's items); what a claimed row shows to others. Any C1/C2/C3 signature change it needs is named as such and stops the slice (BLOCKED) for the deputy. F-WRK-2, F-SHW-5.
2. The kit's `Worklist` takes an item in place through a claim (no navigation), shows a row claimed by someone else as taken, and offers it again once the claim lapses; kit tests show each red under its mutation; the copies in ui/ and the capabilities' `copy-ui-kit --check` stay in step. F-SHW-5, F-WRK-3.
3. On a real watane with attitudes' demo space, a person and a role take from one list: the role skips what the person claimed, and a role the participant has not allowed cannot take what the person can. F-WRK-2, F-WRK-4.
4. With the network blocked, attitudes installs, runs its demo, takes a claim and runs a role; the page makes no network request and loads no remote asset (a check in the gate). F-SAF-2. Fixes #97 when 1 to 4 hold.
- Touches: design/TECHNICAL.md (worklist section), ui-kit/src, ui-src/src (kit copy, page, tests), ui/, tests/; logic/ only if a claimed row needs its claimer. Interfaces: none change (C1 `claim`/`claims` exist); a needed change is BLOCKED, not built.
- Leaves out: wiring rating's and ranking's worklist asides to claims (their next slices, on this pattern); #53.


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
