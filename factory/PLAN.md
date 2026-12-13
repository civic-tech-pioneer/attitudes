# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### Initiative part: async-first / M3a (recopied 2026-12-13 by Deputy Rock, widened part): ready
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit 005a37e). Builds on: M2 (agentic-harness S480, #318, 91993221, done 2026-12-13), A7 (watane S466, f17b1f2a). Line, verbatim:
| AF2, AF3, AF5 | attitudes | M3a: attitudes on 0.2.0. A role turn as one awaited call through C5-async: `run-role` and `complete-role` fold into one call that returns the attitude id or a typed failure, the claim held across the wait and released on any failure (redoing the known limit R5.1); its recorded-demo cassettes follow the one-call shape; every function of its interface another mod calls (C1-async) and its own other callable interfaces async, unchanged in meaning, errors, grants and the source guarantee; a scripted path for tests and demos | owns "a capability layer: other mods state attitudes as a person or as an agent"; consumes "agentic-harness: roles as agent profiles" | M2, A7 | no | agreed 2026-12-08, widened 2026-12-12 (round 1 ACCEPT, NARROW on wording settled); waits on A7 | |
Story AF2, verbatim: "Alice runs agent roles in her apps: rating's agent raters and ranking's comparer agents finish their work, and a context-editor utterance lands its changes; each turn's answer arrives without the app reading in a loop". Demo: "rating's and ranking's showcase one-click demos, context-editor's page".
Hold (ledger Decisions, binds this project now): "**the hold** binds every mod part of this initiative. Until its own migration part starts, a project builds no new work on host streams, `https-stream`, host durable requests, or timers used to poll for an answer. Work in flight may finish; timers for other uses stay. Reason: under the clean break the human accepted (C1, watane#528), each such use is rewritten in that project's part; this carries watane's own hold (watane PLAN, 2026-12-08) to the mods. No consult found work in flight that it stops."
Contracts, verbatim:
| C-host2 | watane | every mod | `watane:host@0.2.0`, S434 section 1.3: host streams, `stream-sink`, `stream-producer` and `https-stream` removed; `wasi:http@0.3` to the exact hosts of a mod's grants and account-bound HTTPS for an account the host holds; sessions and toolsets as host resources with today's owner checks; `state.commit`; `timers` kept, `timer-sink.fired` async; collect and subscription functions carry no future, stream or resource; since A7 (S466) they may be async in 0.2.0, each subscription function matching its outlet function, async ABI included, and an outlet may add functions in a compatible version. The memory limit only | watane-dev's Harness fakes and contract tests for async functions (A5); A1's record for the concurrency, cancellation and grant-check facts of D-AF1 and D-AF4 | agreed (the human, C1 to C11, watane#528); changed 2026-12-12 (A7, S466: subscription and collect functions no longer bound to sync) |
| C5-async | agentic-harness | attitudes, context-editor, deliberation | one role or agent turn on the participant's own plan: a tool-less text prompt the caller composes, in a profile it is allowed; its answer with a session or turn id, or a typed failure that keeps not-allowed, refused, unavailable, failed and unreadable apart, as the result of one awaited call; follow the turn live where a page wants; the kernel's deadline and Stop end a turn; dropping the call cancels it. Open for M2: whether a companion mod still offers a profile through the kernel's `offers` collect. Its form is agentic-harness's to design in M2 | owned by agentic-harness: the C5 conformance suite, run against the kernel and the mock harness | agreed 2026-12-08 (round 1, all ACCEPT) |
| C1-async | attitudes | rating, ranking, deliberation, triage | `mods:attitudes/api` on 0.2.0: every function async, unchanged in meaning, errors, grants and the source guarantee; an agent's role turn as one awaited call that returns the attitude id it stated, or a typed failure (refused, unavailable, failed), `run-role` and `complete-role` folded into it; a scripted path for tests and demos (its form is attitudes' to design in M3a). Replaces C1-roles (2026-12-08), which kept C1's other calls sync | owned by attitudes: C1's conformance suite, extended for the role call and moved to async | agreed 2026-12-12 (attitudes, rating, ranking, deliberation, triage ACCEPT, round 1) |

### S493 attitudes: a role turn is one awaited call, and the interface other mods call is async (async-first M3a, C1-async, C5-async)
Sketched 2026-12-13 by Deputy Rock. Main line: AF2 and AF3 (ranks 2 and 3) both wait on M3a; rating M3b and ranking M3d build on it next. Builder Codex, reviewer Claude. The adversary runs (the source guarantee: an attitude stated as a person or as an agent).
1. A caller runs an agent's role turn with one awaited call (C5-async underneath) and gets back the attitude id the agent stated, or a typed failure (refused, unavailable, failed); `run-role` and `complete-role` are folded into it; the claim is held across the wait and released on any failure (known limit R5.1 redone).
2. Every function of attitudes' interface another mod calls (C1-async) and its other callable interfaces are async on `watane:host@0.2.0`, unchanged in meaning, errors, grants and the source guarantee; their contract tests pass for rating, ranking and deliberation as consumers.
3. The recorded-demo cassettes follow the one-call shape, and a scripted path serves tests and demos with no provider.
- Touches: this repository only (WIT, source, tests, cassettes, specs). Interfaces changed: C1-async (attitudes provides; rating, ranking consume next), C5-async consumed as agentic-harness built it in S480.
- Constraints: the hold is lifted for this part (its own migration part); no new host streams or polling timers. Consumers (rating M3b, ranking M3d) follow in their own slices once this merges.
- spec-check: not run by the deputy (context near handover); the foreman's first task runs it on attitudes' specs and reports contradictions as a question.

## Done

## Deputy decisions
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
