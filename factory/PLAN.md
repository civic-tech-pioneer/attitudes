# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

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


## Sketched

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

## Waiting on the human

## Friction

## Suite time
