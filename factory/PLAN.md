# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S507 attitudes upkeep: a dropped role turn frees its claim at once (guard)
Upkeep lane. Issues: #132 (guard: C1-async breach seen from ranking S499), then #128 and #135. Smaller than the size rule: a guard for the C1-async contract that rating and triage build on now. New fact since S500 (watane S502, watane#761 ruling, #132 comment 2026-12-13 22:31Z): the host does resolve `caller.on-cancel()` promptly, but host TECHNICAL 6.6 step 7 (b) refuses the cancelled callee's state writes, so the release on the cancelled branch cannot land. The release has to run from a live task of attitudes' own; watane will not allow writes after cancellation (that would be the human's call).
1. A consumer that polls `role-turn` and drops it, on the real host (the newest watane rc), finds `api.claims` without that claim right after (no wait for the TTL), and a retry at once is not `refused`: the S500 drop probe (`S500_DROP_PROBE=1 python3 tests/role_mock.py`) turns green and joins the default gate if it can run there, else the PR says which CI job runs it. C1-async, F-AGT claim rules.
2. The release does not write from the cancelled call: it runs from a call or task that is itself live, and a test shows a claim from a dropped turn is gone before its TTL. If no live attitudes code runs between the drop and the retry without changing a contract, the slice stops with `BLOCKED S507`: the options and a recommendation.
3. #128 holds as stated (the mock asserts that declaring registers the client, a refused `check` prevents `start`, completion calls `cancel`), and each item of #135 holds or the PR says which it leaves and why (`Refs`). S500 r1 P1.5 (`host_caller::cancelled()` before `select`) is done or made moot.
- Touches: this repository only (`logic/`, `tests/`, `design/TECHNICAL.md`, `factory/tasks/`; `wit/` only if outcome 2 needs it, which then blocks first). Interfaces: none changed; C1-async's WIT stays as S493 built it.
- Constraints: no change to watane, rating or ranking; the claim TTL stays as the backstop and A1.3's limit line is updated to what holds after this slice.
- Protects: guard (#132), polish (#128, #135).

## Done

## Deputy decisions
- 2026-12-14 (Deputy Rock, rung 1) S507 BLOCKED e2966e4f (timer world change to release a dropped turn's claim): option D, no WIT/world/C1 change. A claim carries its instance nonce and turn; the cancel branch marks the turn dead in memory; a live call treats a claim of a dead turn or an old instance as released. Clause: watane spec TECHNICAL C2 (one instance per mod), host 6.6 step 7 (b). Undo: cheap (attitudes logic only).
- 2026-12-13 (Deputy Paper, rung 1) S500 BLOCKED c4f9e96 (dropped role-turn keeps its claim): watane already promises `caller.on-cancel()` resolves (host 6.6 step 7 (b)); rc.9 breaks it: watane#755. S500 delivers #131/#128 work with Refs #132 and a TECHNICAL 5 known limit; probe opt-in. Undo: cheap (rerun the probe on the fixed rc, drop the limit line).
- 2026-12-13 (Deputy Paper) S500: sketched as an upkeep guard without a full spec-check: its doc edits are the ones #131 lists, checked by the S493 reviewers. Undo: cheap.
- 2026-12-13 (Deputy Scissors, Rock) S493: r1 F1.1 fixed, P1.3 P1.4 P1.7 P1.8 fixed now; the rest of r1 polish and r2 P2.1 P2.2 to upkeep #131. r2 proposed risks A2.1 (a final write refused for a host state limit strands the claim to its TTL) and A2.2 (a release after a part-staged final write reads staged state) accepted until #131 lands their cheap fixes; until then TECHNICAL 5's "removes the claim when ... the final write fails" holds only for failures the mod sees. Undo: #131.
- 2026-12-07 (Deputy Rock) S420 r1: accepted the test-proof risk at tests/role_mock.py:150 (the CSP probe matches the blocked WebSocket URL by prefix; another matching CSP event during the probe would be needed). Record in design/TECHNICAL.md 10, Offline page. Undo: match the full URL.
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
