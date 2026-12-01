# Done

### S236: the attitudes core: one store of attitudes, aggregates on it, and the confirm page (Initiative part: collective-stack / P1)

Sketched 2026-12-01 07:20 UTC by Deputy Scissors. Builder codex by rule 3 (last two: S234 claude, S235 codex), reviewer claude. Main line: the first part of the collective-stack initiative; rating P2 and ranking P3 build on it. spec-check not run: the decomposer traced this part against attitudes' three design files today (ledger dfa65fc). Size: a whole capability; if the foreman's plan passes 20 tasks it comes back as a split proposal (`BLOCKED`).

Initiative part: collective-stack / P1, ledger https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md (dfa65fc). Copied verbatim from the ledger:

Stories:
| 1 | ST1: Alice rates her backlog with two agent raters and sees where they split | rating showcase page: one-click demo, lens switch people/agents/both, split and divergence marked, worklist | attitudes core (D1, demand 4), rating (3), watane interface test (D11) | agreed |
| 2 | ST2: Fay orders items by comparing pairs; two comparer agents make the top five sure | ranking showcase page: one-click demo, own and pooled order, top-k sure/likely, next-pairs worklist | ranking (3), refs naming two subjects (D2) | agreed; runs beside ST1 once P1 is done |

Part:
| ST1, ST2 | attitudes | P1: the L1 store (subjects with ordered refs, state/draft/retract, current, provenance, voices, mute), the attitudes-agg crate (Aggregate contract, recompute engine, DAG with cycle refusal), lenses, worklists and claims, the role pattern (worklist + writable kinds + voice or draft over a harness profile), replay of a capability's recorded cassette into demo spaces only (provenance "recorded", no agent session), attitudes.wit (C1), the shared SolidJS UI kit, the drafts/confirm page. One home only. Only as far as ST1 and ST2 need. | owns "every perspective is one attitude: author, subject, kind, value, provenance"; "the aggregate contract: an aggregate is a deterministic function of the attitudes it reads; worklists and lenses" | none | no | agreed, ready | |

Contract it provides:
| C1 | attitudes | rating, ranking, deliberation, triage | `attitudes.wit` (attitudes TECHNICAL 7): `subject(space, type, title, body, refs) -> id`, `get(id)`; `state(space, subject, kind, value, prov, voice)`, `draft(...)`, `retract(space, subject, kind, voice)`; `current(space, kinds, subjects?) -> list<attitude>`; `drafts(space)`; `confirm(drafts)` shown in the attitudes page, never by the caller; `claim(space, worklist, item, ttl)`, `claims(space)`; event `changed(space, kinds)`. A capability reads and writes only the kinds it declared (F-SAF-1); the provider learns the calling mod. Plus the attitudes-agg Aggregate contract (TECHNICAL 4: pure, deterministic, versioned, lenses as parameters, worklists as aggregates) and the UI kit (TECHNICAL 6). Recorded cassettes replay only into demo spaces, provenance "recorded". | owned by attitudes: a conformance suite for attitudes.wit and an oracle test of any engine against the recompute engine on seeded random logs; consumers run it | agreed |

Split 2026-12-01 by Deputy Rock (the build team's BLOCKED d51bebe6: 26 tasks). S236 is tasks S236-1 to S236-10 (WIT, local store, subjects, attitude log, queries, confirmation, access control, claims and events, C1 conformance suite, confirm page) and keeps outcomes 1, 2, 6 and the conformance-suite half of 4. Outcome 3, the oracle half of 4 and outcome 5 move to later P1 slices (aggregates: the build team's tasks 15 to 22; demo, roles and UI kit: 11 to 14 and 23 to 26), sketched after S236. The F-SAF-1 declaration and grant encoding is under deliberation (Door C); S236-7 waits on it.

Outcomes (user-sim on the real host with dev's tools; no real provider in the cloud):
1. A mod that imports `attitudes.wit` creates subjects (with ordered refs, including refs naming two other subjects), states, drafts and retracts attitudes, and reads `current` by kind and subject; a kind it did not declare is refused (F-SAF-1), and the provider names the calling mod in provenance.
2. A draft written by a caller is shown on the attitudes confirm page and becomes an attitude only when the person confirms it there; the caller cannot confirm.
3. The attitudes-agg crate computes an aggregate as a pure, versioned function of the attitudes it reads, with lenses as parameters and worklists as aggregates; a cycle among aggregates is refused; the recompute engine passes the oracle test on seeded random logs.
4. The conformance suite for `attitudes.wit` and the oracle test exist and run in CI, ready for consumers (C1's contract tests).
5. A recorded cassette replays into a demo space only, each attitude with provenance "recorded" and no agent session; the shared SolidJS UI kit is in the repository for capability pages.
6. design/VISION.md says "Status: active", as `projects.toml` does.

Touches: the whole repository (first build: the mod, `wit/attitudes.wit`, the attitudes-agg crate, the UI kit, `design/` where the build settles a point). Interfaces created: `attitudes.wit` (C1) and the attitudes-agg Aggregate contract: public, costly to undo; build them as C1 says, and a change to C1 goes back to the deputy (decompose), never into the slice. Constraints: only as far as ST1 and ST2 need; no fakes; no stage 5 sharing; attitudes TECHNICAL 9 Q1 stays open (build the Rust crate; computenet-next's Python model is the reference it is checked against).

Digest: a mod can keep attitudes for a person in one store: subjects with ordered refs, state, draft and retract with basis, current by kind and subject, drafts confirmed only on the attitudes page, F-SAF-1 by declare and per-space approval (D001), voices derived from the caller; C1 conformance suite in CI. Builder codex, reviewer claude; 3 rounds (r1 4/9, r2 1/7, r3 0/7); split at r0. Merged #2 2026-12-01 ~10:20 UTC; in flight ~07:20-10:20 (3 h). Polish and risks: #6-#15.

### S240: aggregates on the attitudes store: the attitudes-agg crate, its recompute engine and oracle (Initiative part: collective-stack / P1, second part)

Sketched 2026-12-01 10:25 UTC by Deputy Paper. Builder codex by rule 3 (last two: S238 claude, S239 codex), reviewer claude. Main line: P1's second part after S236 (merged #2); rating P2 needs the Aggregate contract (D1). spec-check not run: attitudes TECHNICAL 4 was traced by the decomposer and reviewed in S236's three rounds. The ledger rows are the ones copied into S236 (DONE.md), at 9cbb21d: P1, D1, C1.

Outcomes (from S236's split: outcome 3 and the oracle half of 4):
1. The `attitudes-agg` crate computes an aggregate as a pure, versioned function of the attitudes it reads (`current`), with lenses as parameters (voices people/agents/both, basis opinion/assessment/both, weights) and worklists as aggregates (TECHNICAL 4).
2. A DAG between aggregates of one capability; a cycle among aggregates is refused.
3. The recompute engine is the oracle: a test runs any engine against it on seeded random logs, and CI runs it; a consumer can run it on its own engine (C1's oracle test), and design/ says how.
4. A fixture capability mod carries a checked copy of the crate (ledger C1, copied source), reads `current` through C1 on the real host and shows one aggregate and one worklist that change when an attitude is stated.
5. First, the S236 review's guards that the lens and roles slices rely on: Fixes #6 (basis on the confirm card), #7 (TECHNICAL 7 on MCP agents), #9 (validate_voice pins), #14 (boundaries in config.toml).

Touches: a new crate `attitudes-agg/`, a fixture mod under tests, `design/TECHNICAL.md` 4 and 7, `ui-src/` (the draft card only), `logic/src/lib.rs` (voice tests only), `factory/config.toml`. Interfaces: the Aggregate contract (C1's part, TECHNICAL 4): public, build it as written; a change to C1 goes back to the deputy.
Constraints: no fakes; recorded cassettes, roles and the UI kit stay for the next P1 part (outcome 5).

Digest: a capability can compute aggregates and worklists over the attitudes it reads with the attitudes-agg crate (lenses as parameters, a DAG with cycle refusal), check its own engine against the recompute oracle on seeded logs, and carry the crate as a checked copy that survives a squash merge; mod voices follow the authenticated identity, the direct-agent route is gone (F-AGT-5). Builder codex, reviewer claude; 3 rounds (r1 7/8, r2 2/5 stalled on the copy pin, r3 0/5 approve, user-sim ACCEPTED 1-5, adversary R3.1 accepted). Merged #17 2026-12-01 ~12:25 UTC (rebase b70703b); in flight 10:25-12:25 (2 h). Accepted: R1.1, R1.2 (TECHNICAL 7), R2.2 and R3.1 (TECHNICAL 1: blob-fallback header commit is provenance only; consumer CI trusted). Polish #18-#22.
