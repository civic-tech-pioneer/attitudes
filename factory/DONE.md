

### S243: agents take work: roles over a harness profile, the shared UI kit, and recorded demo replay (Initiative part: collective-stack / P1, third part: done; P1 done)

Sketched 2026-12-01 12:30 UTC by Deputy Scissors. Builder codex by rule 3 (last two: S242 codex, S241 claude), reviewer claude. Main line: P1's last part (S236's split, outcome 5), so rating P2 (D1: "lenses, claims; the Aggregate contract and recompute engine; the UI kit") and ranking P3 can start on the real P1. spec-check not run: attitudes TECHNICAL 5 and 6 were traced by the decomposer (ledger 9cbb21d) and the rest reviewed in S236 and S240.
Ledger P1 (verbatim): "the role pattern (worklist + writable kinds + voice or draft over a harness profile), replay of a capability's recorded cassette into demo spaces only (provenance \"recorded\", no agent session), attitudes.wit (C1), the shared SolidJS UI kit, the drafts/confirm page. One home only. Only as far as ST1 and ST2 need." Contract C5 (agentic-harness, verbatim from the ledger): "A client imports `mods:agent@0.1.0` `sessions` (harness TECHNICAL 2.3)". D9: "a tool-less session a mod starts for a role under a profile the participant enabled; a stable role and profile name for the voice label".

Outcomes:
1. A capability ships a role (a harness profile plus the worklist it takes from, the kinds it may write, and voice or draft); the participant enables it per space on the attitudes page; an enabled role claims a worklist item (F-WRK-3), starts a tool-less session through C5, and states in its own labelled agent voice, or drafts for the participant, with the basis its capability gives it (TECHNICAL 5). A role never takes an item another role or a person claimed.
2. A capability's recorded cassette replays into a demo space only, with provenance "recorded" and no agent session; a non-demo space refuses it (TECHNICAL 6, Demo seed; ledger 2026-12-01).
3. The shared SolidJS UI kit (tokens, subject, author and voice, lens switch, worklist, provenance popover, attitude table, the inside view) lives in this repository and is copied into a capability's `ui/` at build, checked like the attitudes-agg copy; the attitudes drafts/confirm page uses it. `deputy compares` against the canvas "Collective capabilities" (TECHNICAL 6).
4. The fixture capability mod (S240) gets one role and a cassette: on the real host, its demo space fills from the cassette, and with the role enabled one worklist item is claimed and answered through C5.

Touches: `logic/` (roles, claims, replay), `wit/attitudes.wit` (C1: only what roles and replay need; a change to C1 goes back to the deputy), `ui-src/` (the kit and the drafts/confirm page), `scripts/` (kit copy), the fixture mod under `tests/`, `design/TECHNICAL.md` 5 and 6.
Constraints: no fakes beyond the human's D12: end-to-end role tests run against agentic-harness's mock harness mod (P12, S239, PR civic-tech-pioneer/agentic-harness#223, in review), which passes C5 conformance beside the kernel; build against it as it is on `slice/S239` until it merges. No real provider in any test (Human answers, watane, 2026-11-25). Polish #18-#22 may ride along where cheap.

Digest: a capability ships agent roles the participant enables per space; roles claim worklist items, run tool-less sessions through C5 and state or draft in their own voice; recorded cassettes replay only into demo spaces; the shared UI kit (canvas look: Inter/Space Grotesk, #17171A, voice marks) lives here and is copied and checked. Builder codex, reviewer claude; 5 rounds (r1 5/7, r2 1/7, r3 0/2, r4 2/3 after the deputy's canvas comparison sent the kit back, r5 0/1). Accepted R1.1-R1.3, R2.1, R2.2, R3.1. Issues #25-#27, watane #319. Merged #24 2026-12-01 ~16:40 UTC (rebase 797f012d).

### S250: a role's agent sees what it is asked about (fix to P1's role pattern; unblocks rating S248 and ranking S249)

Sketched 2026-12-01 ~17:15 UTC by Deputy Paper. Builder claude (rule 4: Codex runs rating S248 and ranking S249, both large; this small fix guards a slice in flight and goes faster beside them), reviewer codex. Smaller than the size rule: it unblocks a slice in flight. Protects *core*.
Finding (rating S248, BLOCKED 5fb2c3b0): `run-role` starts the role's session with only the item id as its text (`logic/src/lib.rs:358`, `[{"type":"text","text":item}]`), so a rater cannot see the scale, the entry or the dimension it must rate (rating F-AGT-1, ranking F-AGT-1: the blind ask shows the criterion and the entry or pair, nothing else).
Outcomes:
1. `run-role` sends the role's session the item subject's stored type, title and body (and its refs' titles where the item's refs name other subjects, so a ranking pair item shows both entries), and nothing else from the store: never another attitude, score or author. The capability writes the blind ask into the item subject it made.
2. Access stays as it is: the item must be in a space and kind the calling capability may read (C1, F-SAF-1); a refused item starts no session. A test shows a role on an item of another identity's kind is refused as before.
3. design/TECHNICAL.md's role section says what the session receives; C1's text in the ledger needs no change ("starts a tool-less session with a text block naming the item" becomes "... with the item's stored title and body"): the deputy asks decompose to record it.
Touches: `logic/src/lib.rs` (run-role), `logic/src/roles.rs`, its tests, design/TECHNICAL.md (role section). Interfaces: none changed in signature; what a role session receives (C1 role pattern) widens to the item's own text.
Constraints: no new call; no attitude values in the ask; the oracle and conformance suites keep passing.

Done 2026-12-01 (PR #30, rebase): a role's agent now gets the item's stored title and body, so roles answer about what they are asked. Builder Claude, reviewer Codex (GPT-6 Sol), 1 round (0/0; user-sim re-run after a missing toolchain). ~3 h in flight.

### S273: a capability shows every attitude behind its numbers, and states a judge's verdict in a judge voice (Initiative part: collective-stack / P14, done)
Sketched 2026-12-02 ~03:15 UTC by Deputy Paper. Builder claude (rule 3: S271 claude, S272 codex), reviewer codex. spec-check aa6f6a2 (diff ba8a4d6, Deputy Scissors 2026-12-02): 0 findings, 4 pairs judged (outcomes 1-3 vs VISION A3, TECHNICAL 7 voice and read rules, TECHNICAL 10 voice boundary), spec-lint 0 errors (not adopted). Small on purpose: it unblocks three consumers' known limits (rating#3, ranking#3 cuts; deliberation S269's interim).
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md, part P14, demands D14 (attitudes#29) and D15 (attitudes#36). D13 (attitudes#31) is NOT in this slice: it waits on the human (ledger Open questions).
P14 ledger row (watane-mods origin/main, verbatim):
| ST1, ST2, ST6 | attitudes | P14 (2026-12-02, from S248, S249, S269): the C1 additions D14 and D15 need, each only as far as its story needs, with C1 contract tests the consumers run: a checked read of every attitude behind a capability's own kinds with its history (superseded, retracted, declined); a checked statement of an assessment a capability relayed from another capability (a C8 verdict), in a labelled role voice of the caller, with the relay's request id in provenance. D13 waits on the human (Open questions). | owns "every perspective is one attitude: author, subject, kind, value, basis, provenance"; "a capability layer: other mods state attitudes as a person or as an agent" | P1 | no | agreed, ready | |
Outcomes (a user-sim checks each on the real programs, `watane-dev serve`):
1. A capability reads every attitude behind its own kinds with its history: superseded, retracted and declined ones, in order, each marked which; the same read checks and omissions as `current` (an unreadable subject is left out, another capability's kinds are refused).
2. A capability states an assessment it relayed from another capability (a C8 judge verdict) in a labelled judge role voice of its own ("judge (Jev) for Bo"), checked like a role completion (role declared by the caller and enabled in the space, output kind declared, item in the space); the relay's request id is in provenance; never `self`.
3. C1 contract tests in the consumers' form (tests/core.json, conformance) cover cross-identity refusal, wrong-kind refusal, unreadable omission and role-disabled refusal; attitudes TECHNICAL 7 shows the additions and 10 records as not protected that attitudes does not verify a relayed verdict's provider (the voice is in the caller's own namespace).
4. Stored attitudes from before the slice read unchanged; a migration note if storage changes.
Touches: the store and interface (`logic/`, `wit/`, `tests/`, `attitudes-agg/` only if needed), design/TECHNICAL.md 7 and 10. Not `ui-kit/`, `ui-src/`, `ui/` (S262 in flight). Interface: C1 changes (additions only); rating, ranking, deliberation adopt it in their next slices.
Merged 2026-12-02 PR #38 (2f0d0e73). A capability now reads every attitude behind its own kinds with its history (C1 `history`), and states a relayed C8 judge verdict in its own enabled judge role voice (C1 `relay-role`). Builder claude, reviewer codex (+ Claude user-sim: Codex env has no toolchain); r1 1/1 (F1.1 history confirmed from any matching source, adversary breach), r2 0/0. ~2.9 h in flight (03:04 to 05:55 UTC).

### S278: a capability runs its one-click demo from its own page (collective-stack P15), and attitudes C1 upkeep

Initiative part: collective-stack / P15 done (2026-12-02, S278, attitudes#41) (https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md), verbatim: "relax "only the owner replays" (attitudes TECHNICAL 10) for empty demo spaces: the capability that made the item may replay its recorded cassette into a space with no live attitudes, naming only its own declared roles and kinds, stamped recorded, opening no session; a space with live attitudes still needs the person on the attitudes page. With C1 contract tests the consumers run." Story ST1, ST2, ST6 (rating, ranking, deliberation drop the D13 known limit once it lands). Builds on P1, P14 (done, S273). Human answer D13 (a), 2026-12-02.
Sketched 2026-12-02 by Deputy Scissors; spec-check 2f0d0e7 (6 findings, all on what this slice changes: folded in below). Builder codex, reviewer claude.
Outcomes:
1. From its own page, a capability (e.g. rating) replays the cassette of an item it made into a space that holds no live attitude (live: any attitude not stamped `recorded`), with no visit to the attitudes page; every replayed attitude is stamped `recorded`, in the capability's own declared roles and kinds only, and no session opens.
2. The same call is refused when the space holds a live attitude, when the item is not the caller's, when a role or kind is not the caller's own declared one, or when the role is not enabled in that space; approved read and write grants still apply (spec-check finding 1: replay today checks grants but not enablement, `logic/src/lib.rs:818-841`).
3. After a person or agent states a live attitude in such a space, capability replay into it is refused, and the owner path (demo mark on the attitudes page) is unchanged.
4. C1 contract tests in the consumers' form (tests/core.json, conformance) cover each acceptance and refusal above; design/TECHNICAL.md 6, 7 and 10 say it: section 7 lists the owner calls (`owner.demo-space`, `owner.replay`, `owner.enable-role`) and the new capability call; section 10 gets a boundary bullet with its files for the demo gate and the `recorded` stamp, and R1.3/R2.1 are rewritten to the new rule; "live" has one meaning (findings 2, 4, 6); FUNCTIONAL names the demo space and `recorded` (finding 5).
5. Upkeep, each issue's check, `Fixes #n` in the PR body: guard #14 (config `boundaries`); core #35 (api.get loads the whole store: fuel), #9, #7; polish/spec #12, #19, #20, #18, #10, #15, #27, #8, #11, #21, #22, #25 (logic-side tests only: its CSS test waits for S262). #29 and #36 look done by S273: close each with the commit that did it.
Touches: `logic/`, `wit/`, `tests/` (not `tests/role_mock.py`), `attitudes-agg/` only if needed, `scripts/` (not `scripts/screens.py`), `design/`, `factory/config.toml`, docs. Not `ui-kit/`, `ui-src/`, `ui/` (S262, Drift, in flight). Left for after S262: #26, #13, #6 (page work).
Interfaces: C1 gains one capability replay call (additions only); rating, ranking, deliberation adopt it in their next slices. Boundary: attitudes TECHNICAL 10 changes, so the adversary runs.
Constraints: the human's words decide the scope; a space with live attitudes still needs the person. The capability page calling it is the consumers' work, not this slice's.
Merged 2026-12-02 PR #41 (10:08Z). A capability replays its own recorded demo cassette into a space with no live attitude, from its own page, with grants and role enablement checked first; refusals pinned in C1 contract tests. Closed #7 #8 #11 #12 #15 #18-#22 #27 #31. Builder codex, reviewer claude; r1 1/11 (F1.1 grant order, adversary BREACHED), r2 0/3 approve (adversary HELD; user-sim REJECTED on P2.1 test gap, graded polish -> guard issue #42; #43 polish). Accepted risks R-a, R-b, R-c, R-d (D13 (a) consequences). #35 stays open: next attitudes slice. ~1.6 h in flight.

### S282: a read costs what it reads (attitudes#35), so a 30-item board keeps working

Sketched 2026-12-02 by Deputy Scissors. Builder codex, reviewer claude. Main line: ST3 (triage, rank 3 in collective-stack) cannot run its 30-item demo until this lands (triage S275 was cut at r2 on it: a board's get runs out of fuel after ~10 ratings, and a second board in the same home fails with no ratings). spec-check 2f0d0e7 (S278 changed TECHNICAL 6, 7, 10 since; this slice changes the storage section only).
Outcomes:
1. The fuel of `get` and of a batch read of N subjects grows with what it returns, not with the whole store: a test fills a home with many spaces and thousands of attitudes and shows the same read costs about the same before and after (numbers in the PR).
2. Triage's scenario holds on the real host: with attitudes from this branch, Alice's 30-item plan, 10+ rated and confirmed items and a few comparisons, and a second board in another space, every triage `get` succeeds (triage S275's `regress_S275_get_after_session.py` and `regress_S275_second_board_opens.py`, run against this branch, or the same steps scripted here).
3. Writes stay correct under the new layout: every existing C1 contract test, conformance and the agg tests pass unchanged; revocation and withdrawal still remove what they must; a store written before the slice is read (migration, tested) or the PR says why none is needed (TECHNICAL: no space holds real data yet).
4. design/TECHNICAL.md says how the store is laid out and what a read costs; #35 closes.
Touches: `logic/` (store), `tests/`, `attitudes-agg/` only if its reads change, design/TECHNICAL.md storage. Not `ui-kit/`, `ui-src/`, `ui/` (S262 in flight). Interfaces: C1 unchanged (no WIT change); the on-disk layout changes, so the foreman's first task is its design, written in TECHNICAL before code depends on it.
Constraints: no new capability calls; keep the host's state API as watane provides it (sharding over keys, not a new host feature). If the host makes this impossible, BLOCKED with the evidence.

Digest: S282 merged 2026-12-02 12:44 UTC (attitudes#45, rebase 8ea030e0). C1 reads no longer grow with the whole store: get costs the same at any size, a space read pays only for its own space (v2 keyed shards beside v1, migrated on first write). Outcome 1 narrowed (A1.1: a space read still costs the whole space; #35 open for per-subject shards). Builder codex, reviewer claude; r1 2/5, r2 0/3 (deputy took the A2.1 fix), r3 1/1, r4 0/1 approve. Accepted A1.1, A1.3, A3.1, A4.1, A4.2; follow-ups #46. In flight 10:15-12:44 UTC (~2.5 h).

### S290: upkeep: replay grant guard, read cost, draft basis, page polish (attitudes#42, #35, #6, #43, #46, #25, #26, #13)

Sketched 2026-12-02 ~19:10 UTC by Deputy Paper. Upkeep lane (attitudes has no slice in flight); exempt from the size rule. Builder codex (rule 3: S288 codex, S289 claude), reviewer claude.
Outcomes (each issue's check; the PR body lists `Fixes #<n>`, or the team closes an issue already fixed on main with its commit; S282 may already have fixed #35):
1. #42 (guard, first): a test fails when capability replay writes without the write grant.
2. #35 (core): reading one subject costs fuel independent of how many spaces and attitudes the store holds (a test with a large store shows it), or the issue is closed with S282's commit.
3. #6 (core): the confirm page shows each draft's basis (opinion or assessment).
4. #43, #46, #25 (polish, tests and TECHNICAL 10 wording): one grant helper; the tests each issue names pin what it says.
5. #26, #13 (polish, page): the items each issue lists, in Drift as S262 left it; `ui/` rebuilt, never hand-edited.
Touches: `logic/` (replay, reads, the grant helper), `ui-src/`, `ui/` (rebuilt), `ui-kit/` only if #26 needs it, `tests/`, `design/TECHNICAL.md` 10. Interfaces: C1 unchanged (its names and semantics stay; consumers rating, ranking, deliberation and triage build against it). `deputy compares` the page changes against the Drift design.

Done 2026-12-02 21:08 (PR #56, squash c3c72776). Digest: an owner-page replay and a role attitude now check the capability's grants before reading; reads no longer pay for other spaces' attitude data; the owner page loads a space by name, explains refusals in plain words (not_granted: approve the needed kinds) and shows a draft's basis once. Builder Codex, reviewer Claude; rounds r1 3/9, r2 0/5 approve (adversary A2.1, A2.2 accepted by the deputy, user-sim outcome-5 items regraded to polish). In flight ~18:50-21:08. Follow-ups #58 (guard: api.roles error + record A2.1/A2.2), #59, #60; #26 and #13 stay open for their listed items.

### S293: upkeep: the owner page after S290 (attitudes#58, #59, #60, #57, #26, #13) (builder Codex)

Upkeep; exempt from the size rule. One PR, `Fixes #n` per issue it closes; an item left open gets a one-line reason in the PR body.
- Guard first: #58 a failed `api.roles` call is shown as an error and never locks the page; write the deputy's accepted A2.1 and A2.2 into design/TECHNICAL.md section 10 next to R4.2.
- #59 a file that is not a cassette says so in plain words (the review's red test).
- #60 the S290 r2 polish (pin three lines with the review's tests, `displayError` details, #26's accounting).
- #57 bump Playwright so the gate runs on ubuntu-latest again (main's template pins ubuntu-24.04 only for Playwright 1.56).
- #26 and #13: each remaining item fixed or closed with why: focus after a busy button, the native file button, check.sh's `rm -rf ui-src/node_modules`, ids and hex, status after Approve, Withdraw, Enable role and Mark as demo.
Outcomes: each issue's check holds on the real host and in the page tests; the gate runs on ubuntu-latest.
Touches: attitudes only: `ui-src/`, `ui/` (rebuilt), `.github/workflows/` (the runner line only), `check.sh`, `design/TECHNICAL.md` 10, `tests/`, `factory/tasks/`. Interfaces: none changed.
Digest: the owner page keeps focus on the same control through host changed events (keyed rows), reports each action's result (Enable/Disable role names the action taken), never locks on a failed api.roles, and shows plain errors for a non-cassette file. Builder Codex, reviewer Claude, 4 rounds (2/3, 2/4, 1/3, 0/0); deputy rulings: keyed rows, no event-time focus restore; accepted risks in TECHNICAL 10 (enable-role binds a name; a never-returning call); draft-edit reset and checkbox re-tick -> #63. Merged attitudes#62 (rebase e688db92) 2026-12-02 23:42, ~2.5 h in flight.

### S304: upkeep: drafts survive live refresh; rating's link opens the right space (attitudes#63, #64, #26) (builder Codex)

Upkeep; exempt from the size rule. One PR, `Fixes #n` per issue it closes; an item left open gets a one-line reason in the PR body. spec-check e688db9 (Sonnet, no Codex confirm; local report): no conflict above medium; findings 1 and 2 are settled by the decisions below, written into the specs in this slice.
- Core first, #63 (F-AGT-2): a host `changed` event never changes a draft value the owner is editing, and Confirm stores exactly what the page shows. The review's red test `regress_s293_draft_edit_survives_changed_event` goes in first. If the draft itself changed underneath (declined, confirmed or replaced elsewhere), the page says so beside the edit instead of silently swapping it.
- #64: the page opens on the space `?space=<space>` names (when the owner has it) and, with `#drafts`, on its pending drafts; an unknown space falls back to the default with a plain note. Rating's link (rating TECHNICAL 7 N6) then lands where it promises.
- #26: each remaining item fixed or closed with why.
- Write the two new rules into design/FUNCTIONAL.md (next to F-AGT-3 and F-SHW-2) and the TECHNICAL lines that realise them (6 Live, the page section), with `Realises:` lines for F-AGT-2, F-AGT-3 and F-SHW-2 (spec-check finding 4).
Outcomes (user-sim, real host): (1) the owner types into a draft's value, an agent's attitude arrives, the typed value stays and Confirm stores it; (2) rating's "confirm drafts" link opens attitudes on that space with the drafts in view; (3) #26's items each hold or are closed with why.
Touches: attitudes only: `ui-src/`, `ui/` (rebuilt), `design/FUNCTIONAL.md`, `design/TECHNICAL.md`, `tests/`, `factory/tasks/`. Interfaces: none changed (the URL form is rating's link, already shipped).
`deputy compares`: the drafts card during an edit and after a refresh, at 1280 and 375 px, light and dark, against the showcase canvas.
Digest: an owner can edit a draft through live updates and confirm the bytes shown; rating's ?space=<space>#drafts link opens that space with the drafts in view, and a bad linked name falls back to default with a note; #26 items held or explained. Builder codex (GPT-6 Sol), reviewer claude; r1 2/4, r2 1/3 (stalled; deputy cut: a background refresh waits for the foreground one), r3 0/4 approve; deputy compare (Sonnet, stub host) passed; merged 2026-12-03 05:26 UTC (PR #66, 0ba947c6), ~2.3 h in flight. Accepted: R2.1 (linked names: only Cc/Cf fall back, TECHNICAL 6/10), A3.1 (stale refresh race, -> #71). Polish -> #67-#70, #72.

### S308: attitudes upkeep, the S304 follow-ups (#67 to #72)

Sketched 2026-12-03 05:30 UTC by Deputy Scissors. Upkeep lane, exempt from the size rule (no story is ready on the ledger). Builder claude (rule 3: S306 and S307 are Codex), reviewer codex. spec-check: not rerun (one TECHNICAL 10 line, no rule changes).
Issues, docs and correctness first: #71 (record the accepted stale-refresh race in design/TECHNICAL.md 10 beside "a host call that never returns"), #70 (a card from the old space stays after a Load of another space; after each Confirm focus jumps to the top: focus the next draft or the drafts heading), #67 (Drop on a card flagged "handled elsewhere" clears the stale card), #68 (focus stays on the button while Confirm or a role toggle runs: aria-disabled with a handler guard), #69 (a linked space with no drafts and no history says so in a note), #72 (the draft header shows the role's name; the voice id goes behind Technical details).
Outcomes (user-sim, on the real programs):
1. Confirming three drafts one after another never sends the page back to the top, and keyboard focus is never on the page body while an action runs (#70, #68).
2. Loading another space, or dropping a card flagged "handled elsewhere", leaves no card from before in the list (#70, #67).
3. A mistyped `?space=` link shows a note that the space has nothing in it (#69); the draft header names the role, with the voice id under Technical details (#72).
4. TECHNICAL 10 holds the A3.1 line (#71). The PR body lists `Fixes #n` per issue closed.
Touches: `ui-src/`, `ui/` (built), `design/TECHNICAL.md` 10, `tests/`, `factory/tasks/`. Interfaces: none (C1 unchanged).
Constraints: no edits outside attitudes; the S304 refresh rule holds (a background refresh waits for the foreground one; no new refresh state). `deputy compares`: the drafts card (header, focus after Confirm) in light and dark at 1280 and 375 px against Drift.
Merged 2026-12-03 PR #74. The Drafts card keeps focus on Confirm and role toggles, drops stale cards, notes an empty or missing linked space, and keeps the raw voice id behind Technical details. Builder claude, reviewer codex (GPT-6 Sol); r1 0/0 approve, with user-sim rerun on the static ui/ build (the first try could not reach Vite). Deputy compare PASS (Drift kept, light and dark, 1280 and 375 px). Risk -> #75. Upkeep. ~1.2 h in flight.

### S311: the attitudes kit and inside view at parity with the design comparison (builder claude)

Sketched 2026-12-03 06:50 UTC by Deputy Rock. Parity lane: the collective-stack stories ST1 to ST4 and ST6 are done; ST5 and later wait on the human. This slice also feeds the other capabilities: ranking, triage and deliberation wait for the kit value component (#51) to make their numbers glide. Builder claude (rule 3: S309 codex, S310 codex), reviewer codex. spec-check was not rerun: the design last changed in S308 (d08b66b), whose review read it against the code, and this slice adds no rule. It builds F-SHW-2, F-SHW-3, F-SHW-4, F-SHW-6, F-SHW-7, F-SHW-8, F-ATT-4 and F-AGG-3.

Story: Alice opens her space's inside view on the attitudes page. The aggregates appear as a graph, which aggregate reads which, and an arriving attitude visibly flows into its node while the value glides. She selects a node and sees its value under her lens and every attitude behind it. She lists every stated attitude in the space, sorted by author. A legend tells her what the person and agent marks mean. Capability pages get the same value component and legend from the kit. From the feature-by-feature comparison with ComputeNet's inspector demo (2026-12-02): issues #47 to #52.

Outcomes (a user-sim checks each on the real programs: attitudes and a fixture capability with two aggregates, one reading the other, on the agentic-harness mock):
1. A kit `AggregateValue` shows a number, tweens from the previous value (none under reduced motion), and opens the attitudes behind it (#51; F-SHW-2, F-SHW-3).
2. A kit `Legend` disclosure, closable by keyboard, explains the person and agent marks, opinion and assessment, and draft and stated. A capability can add its own entries (#52; F-SHW-7).
3. The inside view draws the aggregates as nodes and their reads as edges. It is usable by keyboard and at phone width, and is ready for a capability page to embed (#47; F-SHW-6, F-SHW-8). An arriving attitude visibly enters its node and the node's value animates, with no motion under reduced motion (#48).
4. Selecting a node shows its value under the current lens and the attitudes behind it in the kit's attitude table (#49; F-AGG-3). The attitudes page lists every stated attitude in the space in `AttitudeTable`, sortable by author, with the lens applied (#50; F-ATT-4, F-SHW-4).
5. Upkeep: the accepted risks of S304 and S308 are recorded in design/TECHNICAL.md section 10 (#71, #75).

Touches: attitudes only: `ui-src/` (the page and `ui-src/src/kit/`), `ui/` (rebuilt), `tests/`, the design/TECHNICAL lines that record these parts as missing, and `factory/tasks/`. Interfaces: the kit gains two components (`AggregateValue`, `Legend`) and an embeddable inside view. Capabilities copy the kit, so these are additions only: no existing kit component changes its props. C1 and the WIT are unchanged. No other attitudes slice is in flight.
Constraints:
- Leaves out #53 (the sparkline needs a FUNCTIONAL rule).
- The graph needs no new dependency, or only one that the attitudes TECHNICAL allowlist already names. Hand-made SVG is fine.
- On a phone, a row and its opened detail each take their own full-width line (the S301 r5 lesson).
- `deputy compares`: the inside view, a selected node and the legend, light and dark, at 1280 and 375 px, against ComputeNet's inspector demo (screenshots on the PR). Mac-only: none.

Done 2026-12-03 (PR #78, 28bbf322): the kit and inside view at parity with the design comparison; the legend reads at desktop widths, a failed read shows an error while owner actions stay. Builder Claude, reviewer Codex, 3 rounds (1/0, 0/0 + deputy compare D2.1, 1/0 test-only). Follow-up #81.

### S315 attitudes upkeep (#80, #79, #81, #75)
Upkeep lane; exempt from the size rule. Builder Codex, reviewer Claude. `deputy compares` (#79, #81 change the kit table and the inside view).
1. #80 (core): every requirement id of `design/FUNCTIONAL` that has behaviour is named by the test that checks it; each id with no behaviour behind it is listed in the PR body with why. Fixes #80.
2. #79 (polish): the kit `AttitudeTable` takes its first heading from its caller; the attitudes page keeps "Subject", a caller may pass another. Fixes #79.
3. #81 (polish): node ids in the inside view wrap only at token boundaries (or are truncated with the full id on hover), at 375 and 1280 px. Fixes #81.
4. #75 (polish): the S308 accepted risk (a linked-space history call that throws falls back to the default) has its one line in `design/TECHNICAL` 10. Fixes #75.
Touches: `ui-src/` (kit table, inside view), tests, `design/TECHNICAL.md`. No interface with another project changes.

Done 2026-12-03 (PR #84, 4b2d14e2): every behavioural FUNCTIONAL id is named by the test that checks it; a kit caller names the table's first column; inside-view ids, labels and notes are cut with an ellipsis and show their full text on hover; the S308 risk is recorded. Builder Codex, reviewer Claude, 2 rounds (2/4, 0/4) + deputy check (P2.1 guard script removed, D2.1 label title). ~2 h in flight.

### S329 attitudes: retract your own attitude from the page, and open the page on one attitude
Sketched 2026-12-04 04:00 UTC by Deputy Scissors. Builder Codex (rule 3), reviewer Claude. Issues: #85 (core). Unblocks ranking #41 and deliberation #27, which link here to retract.
1. On the Attitudes page, beside each of the person's own attitudes (any kind, self voice and their agents' drafts), a retract control removes it; the aggregates and every consumer's view forget it on the next change event. F-ATT-2, F-APP-4. Fixes #85.
2. Another mod's page can send the person to the Attitudes page opened on one attitude (subject and kind), scrolled to it and highlighted, with its retract control in reach; an unknown or retracted target says so in one line. F-APP-4.
3. Retract stays the person's act on this page: no other mod gains a way to retract the person's self voice (the C1 voice check is unchanged).
- Touches: ui-src/ (page, tests), ui/ (rebuilt), logic only if retract lacks a page call. Interfaces: the link target is a new, documented page address (query or hash) in design/TECHNICAL.md that consumers build; C1 records stay as on main. The kit copy (ui-src/src/kit/) is unchanged, so consumers' kit-sync stays green.
- If the link needs host routing beyond what `?space=` already passes, stop and say so in BLOCKED (that part is watane's).
- Security boundary (design/TECHNICAL.md 10): the voice check is untouched; the foreman runs the adversary on the retract path.
- `deputy compares` the attitudes list with retract controls and the opened-on-one-attitude view at 375 and 1280, light and dark, against the S315 shots.

Done 2026-12-04 (PR #87, adefe46e): a person retracts their own attitude from the page by keyboard or pointer, and a link opens the page on one attitude, scrolled to and highlighted with its retract in reach. Builder Codex, reviewer Claude; 5 rounds (r1 1/7, r2 0/5+D2.1, r3 0/3+D3.1, r4 2/3, r5 0/3), cut at r4 (owner list keeps cards; History there a known limit). Accepted risks R1.1 R1.2 R2.1 R3.1 R5.1. Polish: #88. ~2 days in flight.

### S340 attitudes upkeep: S329 polish, the owner list's names and limits, older page polish (upkeep lane)
Sketched 2026-12-04 08:40 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule). Builder Claude (rule 3: S337 and S339 are Codex), reviewer Codex. Issues: #88 first, then #81, #80, #79, #75 (the build team closes any already fixed on main with the commit that fixed it).
1. #88: each item as listed in the issue, with its red test where the review gave one: the linked card's highlight ring stays in view; TECHNICAL's History limit says what is true; the card value states its base; two own attitudes of look-alike kinds get distinct Retract names (R5.1); the author-line gap; P2.4, P2.5, P3.1 to P3.3. Fixes #88.
2. #81, #79, #75 polish and #80 (core: a test names each FUNCTIONAL id it checks; ids with no behaviour are listed in the PR body), each by its own check. Fixes each, or `Refs` where an id stays unbuilt.
- Touches: ui-src/ (page, kit, tests), ui/ (rebuilt), design/TECHNICAL.md (limits text), tests/fixtures/consumer/wit (sync). Interfaces: none change; the kit's public props stay as on main (other mods copy the kit: kit-sync must stay green there).
- `deputy compares` the owner list at 375 and 1280, light and dark, against S329's merged page: only the listed fixes may differ.

Done 2026-12-04 10:05 UTC (attitudes#90, rebase). Digest: a person follows a link to one of their attitudes and sees the whole highlighted card in view with focus on it, tells look-alike kinds apart before retracting, reads Retract's outcome in plain words, keeps both attitudes on a fast double Enter, and long ids wrap between their parts; the author line reads in one run. Builder Claude, reviewer Codex, 2 rounds (r1 1/3 + adversary focus race after external replacement, accepted by the deputy beside R3.1 in TECHNICAL 10; r2 0/0, user-sim ACCEPTED). Deputy compare vs main at 375/1280 light/dark: no regressions. Fixes #88 #81, closes #79 #75, Refs #80. About 1.5 h in flight.

### S344 attitudes upkeep: requirement pins and the ComputeNet parity issues (upkeep lane)
Sketched 2026-12-04 10:25 UTC by Deputy Paper. Builder Codex (rule 3: S342 Claude, S343 Codex; Codex builds two in three), reviewer Claude. Upkeep lane; exempt from the size rule. spec-check: spec-lint only at f04f859 (PASS, warnings only).
Outcomes are each issue's check:
1. #80 (core): a test names each design/FUNCTIONAL id it checks; the PR lists each id with no behaviour behind it.
2. #47, #48, #49, #50, #51, #52 (ui-parity, opened 2026-12-02): main already has `InsideView` with selection and flows, `AggregateValue`, `Legend` and the owner list sorted by author, so several may be done. For each: check its "Done" line on main; close it with the commit that did it, or build what is left (a selected node shows its value under the lens and the attitudes behind it, F-SHW-3, F-AGG-3; an arriving attitude enters its node and the value animates, none under reduced motion, F-SHW-2, F-SHW-6).
- Touches: ui-kit/, ui-src/ + ui/, tests/; logic/ only where a read lacks a field the page needs (additive). Interfaces: C1 `attitudes.wit` unchanged.
- Leaves out: #53 (needs a FUNCTIONAL rule first).
- `deputy compares` the inside view with a node selected at 375 and 1280, light and dark, against ComputeNet's inspector (`../computenet/inspect/ui`).

Done 2026-12-04 10:42 UTC (attitudes#92, rebase). Digest: every built FUNCTIONAL id of attitudes is named by a test (31 built, 6 left out with reasons); the ComputeNet parity issues #47-#52 were already met on main and are closed with their commits. Builder Codex, reviewer Claude, 1 round (r1 0/6, user-sim ACCEPTED). Fixes #80; polish https://github.com/civic-tech-pioneer/attitudes/issues/93. About 0.5 h in flight.

### S353 attitudes upkeep: the S344 pins made real (#93) (upkeep lane)
Sketched 2026-12-04 13:02 UTC by Deputy Rock. Builder Claude (rule 3: S350 Codex, S352 Codex), reviewer Codex. Upkeep lane; exempt from the size rule.
Outcomes are the issue's checks:
1. #93 P1.1: the F-AGG-1 assertion in `ui-src/src/inside.test.ts` fails when its rule breaks (a mutant shows it red first).
2. #93 P1.2: each id the review names as only partly pinned (F-APP-3, F-APP-5, F-AGG-4, F-SHW-4, F-APP-2) is marked `part` with what is missing, or its missing check is added; F-AGG-2's assertion is named.
3. #93 P1.3: a page test fails when App.tsx stops feeding previous values back (#48 glide; the review's mutant at App.tsx:108).
4. #93 P1.4 and later: each item done, or listed in the PR with why.
- Touches: `ui-src/src/` tests, `logic/` tests only where an id's check is added. No behaviour change, no interface change. Fixes #93 only when every item is done; else `Refs #93`.
- No page change: no deputy compare.

Done 2026-12-04 13:15 UTC (attitudes#95, rebase, 9f5e8eb0). Digest: the S344 requirement pins go red when their rule breaks; the page proves the #48 glide and #49 lens-aware detail; partly pinned ids say what is missing. Builder Claude, reviewer Codex, 1 round (r1 0/1; user-sim rejection was the same comment wording, overruled by the deputy). Refs #93 (P1.5, P1.6 and r1 P1.1 left there). About 30 min in flight.

### S384 attitudes: the worklist pattern, taken in place, and offline (main line, #97)
Sketched 2026-12-05 06:15 UTC by Deputy Scissors. Builder Codex, reviewer Claude. spec-check: Sonnet survey at 07a22c7 (no Codex confirm): no contradiction; gaps are that F-WRK-2 has no mechanism, SHW-5 has no placement rule, and attitudes owns no worklist (each capability does, via C2/C3 `worklist(scale, lens, taker?)`). Smaller than 1,500 lines on purpose: it settles the shared pattern before rating and ranking wire it.
1. design/TECHNICAL.md gains a worklist section: a capability's worklist is always visible on its page and an item is taken in place by a C1 `claim`; a person and a role read the same list for the same space and lens (the `taker` argument only marks what that taker may take or has claimed, it never reorders or hides another's items); what a claimed row shows to others. Any C1/C2/C3 signature change it needs is named as such and stops the slice (BLOCKED) for the deputy. F-WRK-2, F-SHW-5.
2. The kit's `Worklist` takes an item in place through a claim (no navigation), shows a row claimed by someone else as taken, and offers it again once the claim lapses; kit tests show each red under its mutation; the copies in ui/ and the capabilities' `copy-ui-kit --check` stay in step. F-SHW-5, F-WRK-3.
3. On a real watane with attitudes' demo space, a person and a role take from one list: the role skips what the person claimed, and a role the participant has not allowed cannot take what the person can. F-WRK-2, F-WRK-4.
4. With the network blocked, attitudes installs, runs its demo, takes a claim and runs a role; the page makes no network request and loads no remote asset (a check in the gate). F-SAF-2. Fixes #97 when 1 to 4 hold.
- Touches: design/TECHNICAL.md (worklist section), ui-kit/src, ui-src/src (kit copy, page, tests), ui/, tests/; logic/ only if a claimed row needs its claimer. Interfaces: none change (C1 `claim`/`claims` exist); a needed change is BLOCKED, not built.
- Leaves out: wiring rating's and ranking's worklist asides to claims (their next slices, on this pattern); #53.

Done 2026-12-05 (PR #100, rebase 725a51e): the worklist pattern is a TECHNICAL rule: a capability's worklist is taken in place by a C1 claim; on attitudes' own page a person and a role take from one list (the role skips the person's claim, a disabled role cannot take), a taken row shows as taken and is offered again when the claim lapses; attitudes runs offline with no remote request. Builder Codex, reviewer Claude, 2 rounds (r1 1/6, r2 0/3 approve; one BLOCKED answered in scope; accepted: W6.2 stale-space reload, static offline scan gaps, role pick order). Polish -> #101. In flight 06:20 to 07:40 UTC (~1.3 h). Next: rating and ranking wire their worklist asides to claims (needs a C2/C3 claim call: Door C).

### S387 attitudes upkeep: S384's leftovers (upkeep lane, #101)
Sketched 2026-12-05 08:20 UTC by Deputy Paper. Builder Codex, reviewer Claude. Upkeep: exempt from the size rule; no spec-check (upkeep). Protects: guard (1), polish (2 to 4).
1. The offline gate (`tests/offline_s384.py`) refuses a protocol-relative URL (`//host/a`) and the other remote forms the S384 r2 review lists, each shown red by a fixture; the runtime route guard stays. F-SAF-2.
2. With no enabled role matching an item's kind, the worklist says under its heading that enabling a matching role shows the row. F-WRK-2.
3. A row a person has taken stays visible as theirs while their claim holds, even after the matching role is disabled (or, if that needs a C1 change, the limit is written under W6.2 instead: BLOCKED is not needed for that choice). F-WRK-3.
4. R2.1 (the first enabled role of a kind takes the owner's demo claim, a foreign capability's role included) is either fixed by picking attitudes' own role or recorded in design/TECHNICAL.md known limits with an id. Fixes #101 when 1 to 4 hold.
- Touches: tests/ (offline gate), ui-src/src (page, tests), ui/, design/TECHNICAL.md (known limits). Interfaces: none change.
- Leaves out: rating's and ranking's worklist claim wiring (Door C, later).

Done 2026-12-05 (PR #103, rebase 4e2ba24c): the offline gate refuses every remote form S384's review listed; the worklist says to enable a matching role when none is enabled; a taken row's lapse after disabling a role and the role pick order are documented limits (W6.3, W6.4). Builder Codex, reviewer Claude, 1 round (r1 0/5 approve; accepted R1.1, R1.2). Polish -> #104. In flight 07:50 to 08:25 UTC (~0.6 h).

### S394 attitudes: approve what a mod asked for in one click, and S387 polish (upkeep lane; #105, #104)
Sketched 2026-12-05 11:40 UTC by Deputy Rock. Builder Claude (rule 3: S392, S393 Codex), reviewer Codex. Upkeep: exempt from the size rule; no spec-check (no requirement changes). Protects: core (1), polish (2, 3).
1. core: on the Attitudes page, a mod's request can be granted in one click: "Approve all requested" grants exactly the kinds that mod requested and no other; the per-kind boxes stay for a partial grant; nothing is granted before the click. Seen by the human on 2026-12-05: local/deliberation's 16 kinds took 16 ticks (#105).
2. polish: the worklist guidance has its test; the old "Enter an item ID" line hides when the hint shows, and the hint shows only when a listed role's item kind matches the typed id; the offline scanner test asserts "remote reference" in stderr (#104 P1.1 to P1.3).
3. polish: design/TECHNICAL.md: the offline heuristic note moves to section 10 beside F-SAF, without the false "aborts every non-local request" (WebSockets); R2.1 gets a unique id citing W6.4; the accepted R1.1 (static scan shapes) and R1.2 (WebSocket not checked by the runtime replay) are recorded there, or R1.2 fixed cheaply with page.on('websocket') (#104 P1.4, P1.5).
- Touches: ui-src/src (App, the grant view, tests), ui/ (built), tests/ (offline scanner test, role mock), design/TECHNICAL.md. Not the shared kit's files, so the kit copies in other projects stay in sync. Interfaces: none change (the grant is the existing call, once per kind or in one batch of the same calls). Fixes #105, #104.
- `deputy compares` the Attitudes approval view at 375 and 1280 px against main.
- Done 2026-12-05 14:30 UTC, PR #107 2240b6b7. A person grants everything a mod requested in one click ("Approve all requested"); per-kind boxes stay for a partial grant. Builder Claude, reviewer Codex, 1 round (r1 0/0). ~3 h in flight. Leftover #110.
