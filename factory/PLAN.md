# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### Initiative part: async-first / M3a2
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit 0fc2e28). Builds on: M3a (attitudes S493, acf98f0d, done 2026-12-13), M2b (agentic-harness S530, PR #341, in flight; the C5 `session-limit` code). Line, verbatim:
| AF5 | attitudes | M3a2 (new 2026-12-14, D-AF5c): a role turn that cannot start because the role's claim on that item is held by a turn in flight, and one refused by the participant's live-session cap, each fail as its own typed case of the role failure, apart from every other refusal, unavailability or failure; a held claim is reported without taking a second claim; C1's conformance suite covers both; consumers that do not call the role turn keep working | owns "a capability layer: other mods state attitudes as a person or as an agent ..." | M3a, M2b | no | agreed 2026-12-14 (round 1 ACCEPT); waits on M2b | |
Story AF5, verbatim (Stories row 4): "Alice updates to the watane release that drops `watane:host@0.1.0`, and every mod of the collection still works". Demo: "`demo/up.py --check` green on the new release".
Demand, verbatim:
| D-AF5c | T triage (through M3b rating, M3d ranking) | attitudes | AF5: when an agent's role turn cannot start because the role's claim on that item is already held by a turn in flight, or because the participant's live-session cap is reached, the caller can tell those two apart from every other refusal, unavailability or failure, so triage can pace its batches and say which board is blocked | C1-async (changed 2026-12-14), Cr-async (changed 2026-12-14) |
Contracts, verbatim:
| C5-async change (2026-12-14) | agentic-harness | attitudes | in addition to C5-async: a turn refused because the owner's live-session cap is reached is `unavailable` with the stable code `session-limit` leading its payload, emitted for that cause only; other causes keep their codes; callers read the leading code only, the prose after it stays free; a typed case waits for a later `mods:agent` version | owned by agentic-harness: the C5 conformance suite pins the code | agreed 2026-12-14 (round 1) |
| C1-async change (2026-12-14) | attitudes | rating, ranking, deliberation, triage | in addition to C1-async: the role failure gains two cases, `claim-held` (the role's claim on that item is held by a turn in flight; no second claim taken) and `session-limit` (the participant's live-session cap, from C5's `session-limit` code); every other refusal, unavailability or failure stays as it is; rating passes them through by type (C2-async), ranking under the same names (Cr-async) | owned by attitudes: C1's conformance suite, one test per case | agreed 2026-12-14 (round 1) |

### S533: attitudes tells a held claim and a full session cap apart in a role turn's failure (async-first M3a2, C1-async change, C5-async change)
Sketched 2026-12-15 by Deputy Paper; spec-check d82389dc (by a subagent, by hand). Main line: AF5 (rank 4, waits on every part); triage T needs it, and ranking M3d2 waits on this. Builder Codex, reviewer Claude. The adversary runs (TECHNICAL 10 files: lib.rs, attitudes.wit, conformance.py, core.json). Starts once agentic-harness M2b (S530, PR #341) is merged or its interface is stable; builds against it as it stands.
1. A role turn on an item whose claim another turn in flight holds fails as `claim-held`, takes no second claim, and leaves the first turn's claim and answer untouched; today it is `refused` (F-WRK-3, F-WRK-4).
2. A role turn refused at the participant's live-session cap fails as `session-limit`; a refusal for any other cause (not allowed, profile refusal, byte quota, busy, backend down) keeps `refused`, `unavailable` or `failed` as before (F-WRK-4).
3. rating, ranking and deliberation's contract tests and the demos still pass against the changed interface; a consumer that never calls `role-turn` is unchanged (F-WRK-4; no id exists for "consumers keep working": covered by C1 contract tests).
- Touches: `wit/attitudes.wit` (`variant role-failure { refused, unavailable, failed }`, line 61, gains `claim-held` and `session-limit`) and its three copies `tests/fixtures/consumer/wit/deps/attitudes/attitudes.wit`, `tests/fixtures/aggregate/wit/deps/attitudes/attitudes.wit` (and the dep copy if present); `logic/src/lib.rs` (`role_turn` active-claim check near line 1766, the `RoleError::Unavailable` mapping near line 1487: read the leading `session-limit:` code only); `tests/conformance.py`, `tests/core.json`, role mock (`tests/role_mock.py`) for one test per case; `design/FUNCTIONAL.md` (2.5), `design/TECHNICAL.md` (section 5, section 7).
- Interfaces: C1's `role-failure` (WIT `wit/attitudes.wit` of this repository, package `mods:attitudes@0.2.0`) gains `claim-held` and `session-limit`; rating (C2-async), ranking (Cr-async), deliberation and triage match on it, so each recompiles and passes the cases through (ranking's M3d2 under the same names). C5 is consumed unchanged: the code is the leading text of the `unavailable` payload.
- Constraints: builds against slice/S530's interface as it stands (no WIT change there; read only the leading `session-limit:`, never the prose after it); edits no agentic-harness file; consumers that do not call the role turn keep working; every other refusal, unavailability and failure maps as today.
- Protects: main line (AF5). PR body: `Refs` the ledger part; `Fixes` none.
- First task, the spec (spec-check d82389dc): FUNCTIONAL F-WRK-4 (or a new F-WRK-5) names a held claim and the participant's session cap as results of their own; TECHNICAL 121-123 (an active claim fails as `claim-held`, no claim written), 139-141 (the two cases and their mapping: a payload that leads with `session-limit:` maps to `session-limit`, a prefix elsewhere stays `unavailable`) and section 7 (353-360) name the two cases. The held-claim check stays before the C5 call.
- Beside S530 (agentic-harness PR #341, branch slice/S530): build against its `session-limit` code as it stands there; if its review changes the code's text, adapt once it merges.


## Done

## Deputy decisions
- 2026-12-14 (Deputy Rock) #146 ruled a fix (S529 outcome 1): no vision or spec line accepts a compromised member receiving later batches, and the spec already refuses compromised members at proposal and excludes them on read. S529 sketched without its own spec-check (upkeep).
- 2026-12-14 (Deputy Scissors) S526 merged on r2 approve (r1 2/7, r2 0/5; adversary BREACHED once, accepted; user-sim ACCEPTED). Accepted A2.1: refresh's per-member ingest retry does not recheck the caller's read grant (nothing reaches the caller, the final write rechecks; the await window predates the slice; the class came back after one fix and the vision promises no per-member revalidation); record it beside S526 A1.1 in TECHNICAL 8.4. Polish to #156-#160.
- 2026-12-14 (Deputy Paper) S522 merged on r3 approve. Accepted A1.1 A1.2 (Rock), A2.1 (shared-ingest offer/refresh keep the raw conflict, #151), A2.2 (two keys read per attempt; same class as A1.1), A3.1 (owner.join convener check once before the retry; pre-existing, same class as S511 A1.2, #153). Undo: the follow-up issues.
- 2026-12-14 (Deputy Paper) S511 merged on r2 approve (r1 2/4, r2 0/2; adversary HELD, user-sim ACCEPTED). Accepted A1.1 (staged state committed after a failed final commit; same class as A2.2), A1.3 (TECHNICAL 8.3 promises it), A1.4 (real-host signing overlap unverified until a controllable signing provider exists). A1.2 (invite/create_shared do not re-check follows or compromised after the prompt; pre-existing) -> #142. Sketched without own spec-check.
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
