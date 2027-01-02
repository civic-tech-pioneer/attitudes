# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S665: attitudes 0.2.2, ready to publish (for dogfood-triage)
Main line: the new access and drafts page (S661) is merged and reaches nobody before a release. The product owner signs vault 0.2.1, attitudes 0.2.2 and the next triage in one sitting, before 2027-01-05 if it can be done. Sketched 2027-01-02 by Deputy Scissors. Builder Codex, reviewer Claude. No adversary: no boundary changes. Small on purpose.

Outcomes:
1. attitudes' own package is `mods:attitudes@0.2.2` everywhere it names itself: `wit/`, code, the tests' own copies, documents that state the current version. Records of earlier versions stay as they are.
2. A mod built against the published 0.2.1, and one built against 0.2.0, link and run against 0.2.2 unchanged: the published rating 0.3.1, ranking 0.2.1, deliberation 0.2.1 and triage 0.3.0 are what people have. The old-consumer checks keep copies at both versions, pinned by digest, and pass.
3. A home written by the published 0.2.1 (commit ccbbdcf8) opens in 0.2.2 as an update and reads the same: spaces, statements, approvals, the consent to state as the person, drafts, roles. The same for a 0.2.0 home, as now. An old draft shows that its date was not recorded.
4. Of #260, P3.1 to P3.4 and P3.6, each with its test; A3.1 and A3.2 recorded. P3.5 if it stays small; say so if not.
5. A release text in plain words for a person who has 0.2.1, in the PR body and in `design/LOG.md`: what they see that is new (the cards, what "This request changed" means, which draft replaces their own answer), what did not change, and nothing to do. For mod makers one line: the page's own interface grew, `api` did not.
6. Nothing else changes: no call of `api`, no stored format.

- Touches: `wit/`, `logic/`, `ui-src/`, `ui/`, `tests/`, `design/`, pins in `.github/workflows/`.
- Leaves out: publishing (the product owner's), the kit and the links in the other mods, #255, #257, #259.


## Sketched

## Done

## Deputy decisions
- 2027-01-02 (Deputy Scissors) S661 merged on r3 approve (r1 8/8, r2 1/10, r3 0/7; adversary BREACHED r1 (3) and r2 (1 blocking), HELD r3; user-sim REJECTED r1 (4) and r2 (1, polish), ACCEPTED r3). Decided: an approval holds for what the card showed, and a changed request must first be acknowledged in its note; `owner.confirm` refuses to replace the person's own statement unless the action is `replace`. Accepted A1.1 to A1.3, A2.1, A2.2, A2.4 (recorded), A3.1, A3.2 (to record, #260). Undo: cheap.
- 2026-12-30 (Deputy Scissors) S648 merged on r3 approve (r1 4/7, r2 1/7, r3 0/4; adversary BREACHED r1 (1), fixed; user-sim REJECTED r1 (2) and r2 (2), ACCEPTED r3). In `per-mod` a null provider pin becomes the publishing key, as a real publish writes it; `--pick-providers` stands for a person who picks. Accepted A1.1 to A1.3 (no source in the package, no withheld grants, SIGKILL leaves the home; TECHNICAL 10). Undo: cheap, it is test code.
- 2026-12-30 (Deputy Scissors, rung 2, triage D001) S646 merged on r2 approve (r1 2/5, r2 0/2; adversary BREACHED r1 (1), HELD r2; user-sim ACCEPTED r1). `replace-agent-set` is a new public call, only for the caller's own agent voice, bound by the first ref of a subject; refusals do not name the entry. The merge hold for the human's answer is lifted: Door C, not H. Undo: revert #243 while ranking does not use it.
- 2026-12-26 (Deputy Scissors) S626 merged on r2 approve (r1 5/9, r2 0/5; adversary BREACHED r1 (1), HELD r2; user-sim REJECTED r1 (1), ACCEPTED r2). An approval turns on statements as the person only when no write was approved in that space before (D1.1). Accepted A1.1, A2.1 to A2.4; A2.1 to A2.4 are recorded with their cheap fixes in the leftovers issue. Undo: cheap.
- 2026-12-26 (Deputy Scissors) S626: an approval given before this slice does not allow statements as the person until the person allows them, because F-AGT-6 says the approval tells the participant, and an earlier one did not. A mod may name the mod it acts for, unchecked (C-state). Undo: cheap (one check, one page line).
- 2026-12-22 (Deputy Scissors, rung 1) S622 merged on r4 approve (r1 5/5, r2 2/4, r3 1/5, r4 0/2; adversary BREACHED r1 (2) and r2 (3), HELD r3; user-sim ACCEPTED r2, r3). r2 was called stalled: ruled one rule for every reader and writer (a stored grant or role setting counts only when the owner's view shows it) instead of accepting the limit, since outcome 3 says a withdrawal holds (F-SAF-1). Accepted: local `get` and `current` read the revision index (about 14 bytes per space); any further case that needs a failed save to persist only part of its puts (store TECHNICAL 7); A3.1, a home with v2 access but no v2 index is refused to capabilities until the first owner write (store TECHNICAL 2). Leftovers: #235. Undo: restore the pre-S622 layout by a migration back; the rulings are lines in store TECHNICAL.
- 2026-12-19 (Deputy Scissors) S601: security: accepted risk A1.1 (marker epoch reveals index creation time; C1-SP "must not infer the existence or activity of any other space") decided by the human ("Accept until #904"), recorded TECHNICAL 10. A1.2 (frozen clock plus wipe reuses an epoch; correctness only) accepted by the deputy, store TECHNICAL 7. Undo: watane#904, then host randomness.
- 2026-12-19 (Deputy Scissors) S590 r3: accepted A3.1 (one marker epoch per home: two colluding capabilities with an outside channel learn only that they share a home; record at design/TECHNICAL.md 10) and A3.2 (v2 keys lost while attitudes-v1 survives can put other spaces' subjects into one shard: needs partial storage loss; #213 P3.1 closes it). User-sim REJECTED graded polish P3.6 (first write into a revision-0 space answers reread-all; safe). Undo: cheap (#213).
- 2026-12-18 (Deputy Scissors) S582 r1: accepted A1.1 (voice uniqueness assumes the host identity grammar, one `/`; recorded at design/TECHNICAL.md 10); P1.7 (page names a judge only by raw voice) left out, in #210. r2: accepted A2.1 (the judge label on the draft card is the relaying capability's claim, as store TECHNICAL 5 already says). Undo: cheap.
- 2026-12-18 (Deputy Scissors) S582 sketched without its own spec-check (the decompose consult read the owning sections). Undo: cheap.
- 2026-12-16 (Deputy Scissors) S572 r1: accepted A1.1: the network-error regex knows only the standard Chromium, Safari and Firefox messages; other wording shows the raw message (recorded via #206). F-WRK-2 reported unbuilt (confirmed by review): moved to #207 (requirement, trace step 3). Undo: cheap.
- 2026-12-16 (Deputy Scissors) S572 sketched as attitudes upkeep without a spec-check. Undo: cheap.
- 2026-12-16 (Deputy Scissors) S565 sketched as attitudes upkeep without a spec-check. Undo: cheap.
- 2026-12-16 (Deputy Scissors) S561 merged on r2 approve (r1 2/5, r2 0/6; adversary HELD; user-sim REJECTED 1 on #193 P1.4 'Failed to fetch' next step only, graded polish: #193 is polish and the sketch took it where cheap; PR body changed to Refs #193, the open parts commented on #193). Accepted A1.1 (under S540 A2.1) and A2.1 (convener row title can pass for page text; same class as S554 R1.1); their spec lines go in via #197. Polish #198. Undo: reopen as a slice.
- 2026-12-15 (Deputy Rock) S545 sketched as attitudes upkeep without a spec-check. Undo: cheap.
- 2026-12-15 (Deputy Rock) S540 merged on r2 approve (r1 1/2, r2 0/4; adversary HELD; user-sim REJECTED 1 = A2.1). Accepted A2.1 (a >64 concurrent burst after dropped turns can be refused below the cap: three unusual events, class of the recorded "failed list or delete can leave the cap full"), A2.2 (tight C5 `list` polling up to 3 s at a cap held by running sessions; a granted capability's own calls), A2.3 (cleanup assumes C5 reports a role turn `idle` only once its answer is ready; raised with agentic-harness). Lines in design/store/TECHNICAL.md.
- 2026-12-15 (Deputy Scissors) attitudes#179 settled by decompose (ledger D-AF5s): the caller frees role sessions through C5's existing `delete` rather than the kernel freeing them (that would break agentic-harness AGT-F-13). S540 carries it; handed out ahead of the spec-structure draft #162.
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
- S654 (2026-12-31): attitudes 0.2.1 is additive on the published 0.2.0 (16a2c0d); an approval from before S626 does not cover stating as the person, so each page asks once and never falls back to a draft silently. No migration under a publisher key for rating, ranking, deliberation: their published versions could not write there.

## Human answers
- 2026-12-22 (the human, to Deputy Paper, on S608 A1.1, asked "accept the S601 residual and merge?"): "Accept and merge". The residual stands as design/TECHNICAL.md 10 records it (homes indexed by S601's code keep a clock-derived epoch until a rebuild). Undo: a stored epoch-source field that triggers one redraw.

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
