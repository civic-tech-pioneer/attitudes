# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S397 attitudes: three people share one space, each from their own watane (stage 5, P18 build half)
Sketched 2026-12-05 ~14:50 UTC by Deputy Scissors. Main line. Initiative part: collective-stack / P18 (as S396 above; the part and its fake verbatim there). Builds the design of S396 (PR #109, `design/sharing/`), sketched at once under the design-slice rule. Builder Codex (rule 3: S391 codex, S396 claude), reviewer Claude. Handed out once S396's round-1 answers are on `slice/S396`; it builds against the design and SPEC.diff as they stand there, edits none of `design/sharing/`, and merges main once S396 merges, adapting to what review changed. Runs on watane's own fakes (FAKES-AHEAD yes); done only on the real watane 0.1.4 (the human's standing OK, 2026-12-05).
1. Alice convenes a shared space and invites Bob and Carol, people she follows; each joins from the invite on their own home; joining signs nothing (F-SHR-1, F-SHR-2).
2. Bob states attitudes and shares: one confirmation in the watane app signs one batch, written as a file in his granted folder for his static host; a refusal, a missing identity or an oversized batch changes nothing; before the first share the page says the space is public (F-SHR-3, F-SHR-4, F-SAF-3).
3. Carol's home fetches each member's newest batch from their followed location (or takes it handed in as a file), checks it over watane's signed-message form against that member's followed key, and shows every member as shared (when), missing, silent or excluded, with the reason; a forged, altered, replayed, older, other-space or wrong-author batch is refused and its reason shown (F-SHR-5, F-SHR-7, F-SHR-10).
4. Every home holding the same batches shows the same current attitudes (newest batch per author) and aggregates, and says which batch of each member it used; subjects reach a member who joins later (F-SHR-6, F-SHR-9).
5. C10: a capability reads members and their current attitudes, hears when a new batch arrives, and asks for a share in one confirmation, each only within its approved kinds; C10's contract tests pass on three fixture homes (F-SHR-8, F-AGT-6).
- Touches: wit/attitudes.wit (C10), logic/ (space, membership, batch, fetch and check), ui-src/ and ui/ (shared space, members, share), tests/, design/FUNCTIONAL.md and design/TECHNICAL.md (applies S396's SPEC.diff). Not `design/sharing/` (S396's). Interfaces: C10 (public, consumed by rating P20), as S396 designs it; C9 consumed through watane's fakes by the exact names `watane:host/identity-sign@0.1.0`, `watane:host/followed-keys@0.1.0`, `watane:host/picked-folder@0.1.0`.
- Constraints: no signature form of attitudes' own (watane's P17 form); no W4; leaves, removals, re-invites, lenses over remote authors and agent voices in a shared space (Q2) left out. Boundary: design/TECHNICAL.md 10 "Shared batches": the adversary runs.
- spec-check: S396's review is the check of the diff it applies (design slice); none before this sketch.
- `deputy compares` the shared-space pages with the design's page brief (DESIGN.md) at 375 and 1280 px.

## Done

## Deputy decisions
- 2026-12-05 (Deputy Scissors) S394 r1: accepted the test-proof risk at tests/role_mock.py:144 (any WebSocket constructor error passes as a CSP refusal; real-host replay passed) -> #110; approval view compared with main at 375/1280: one extra wrapped row at 375, just as good. undo: #110.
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
