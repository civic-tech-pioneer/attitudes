# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S420 attitudes: upkeep: shared-space sharing fixes and test proofs (#114, #118, #110, #119)
Sketched 2026-12-07 ~05:10 UTC by Deputy Scissors. Upkeep lane (exempt from the size rule; no spec-check: it only fixes a known limit and renames one label). Builder Claude, reviewer Codex.
1. #114 P3.1 first (it is a known limit today): a shared-space batch never carries a kind the receiving side refuses; the owner page cannot stage one, and the known-limit line goes. Then P3.2 to P3.5: the round-2 helpers' call sites are pinned by tests, the page says a sentence for each sharing state named there, a payload of exactly 65,536 bytes is tested, and "Not protected Q2.1" gets an id in the R/S style.
2. #118: the pin test fails when all vendored copies of the host WIT change together, because it compares them with a source independent of those copies.
3. #110: the role_mock WebSocket test passes only on the CSP refusal itself, not on any constructor error.
4. #119: the preview's share step names the watane app where a home without it cannot share.
- Touches: `logic/src/sharing/`, `logic/src/lib.rs` (pinning only), `ui-src/src/SharedSpaces.tsx`, `tests/`, `design/TECHNICAL.md` (the label and the known-limit line). No interface between projects changes.
- Constraints: `Fixes #<n>` for each issue fixed; an item already fixed on `main` is closed with its commit.

## Sketched

## Done

## Deputy decisions
- 2026-12-06 (Deputy Rock) S406: merged with outcomes 2 and 3 (three real homes fetching over public hosts; grant withheld/withdrawn on the real host) UNVERIFIED by both user-sims (Codex and Claude): the Linux release has no app, and the real build refuses loopback hosts; no failure found, outcomes 1 and 4 hold. Accepted as a verification limit, not a boundary: the ST5 demo on real installs (Mac app homes, public hosts) runs them next. Same call as S401 (rating). Undo: a fix slice if ST5's demo finds a failure.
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
