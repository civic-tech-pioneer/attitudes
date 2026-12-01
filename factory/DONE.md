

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
