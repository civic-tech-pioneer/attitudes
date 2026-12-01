# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S243: agents take work: roles over a harness profile, the shared UI kit, and recorded demo replay (Initiative part: collective-stack / P1, third part)

Sketched 2026-12-01 12:30 UTC by Deputy Scissors. Builder codex by rule 3 (last two: S242 codex, S241 claude), reviewer claude. Main line: P1's last part (S236's split, outcome 5), so rating P2 (D1: "lenses, claims; the Aggregate contract and recompute engine; the UI kit") and ranking P3 can start on the real P1. spec-check not run: attitudes TECHNICAL 5 and 6 were traced by the decomposer (ledger 9cbb21d) and the rest reviewed in S236 and S240.
Ledger P1 (verbatim): "the role pattern (worklist + writable kinds + voice or draft over a harness profile), replay of a capability's recorded cassette into demo spaces only (provenance \"recorded\", no agent session), attitudes.wit (C1), the shared SolidJS UI kit, the drafts/confirm page. One home only. Only as far as ST1 and ST2 need." Contract C5 (agentic-harness, verbatim from the ledger): "A client imports `mods:agent@0.1.0` `sessions` (harness TECHNICAL 2.3)". D9: "a tool-less session a mod starts for a role under a profile the participant enabled; a stable role and profile name for the voice label".

Outcomes:
1. A capability ships a role (a harness profile plus the worklist it takes from, the kinds it may write, and voice or draft); the participant enables it per space on the attitudes page; an enabled role claims a worklist item (F-WRK-3), starts a tool-less session through C5, and states in its own labelled agent voice, or drafts for the participant, with the basis its capability gives it (TECHNICAL 5). A role never takes an item another role or a person claimed.
2. A capability's recorded cassette replays into a demo space only, with provenance "recorded" and no agent session; a non-demo space refuses it (TECHNICAL 6, Demo seed; ledger 2026-12-01).
3. The shared SolidJS UI kit (tokens, subject, author and voice, lens switch, worklist, provenance popover, attitude table, the inside view) lives in this repository and is copied into a capability's `ui/` at build, checked like the attitudes-agg copy; the attitudes drafts/confirm page uses it. `deputy compares` against the canvas "Collective capabilities" (TECHNICAL 6).
4. The fixture capability mod (S240) gets one role and a cassette: on the real host, its demo space fills from the cassette, and with the role enabled one worklist item is claimed and answered through C5.

Touches: `logic/` (roles, claims, replay), `wit/attitudes.wit` (C1: only what roles and replay need; a change to C1 goes back to the deputy), `ui-src/` (the kit and the drafts/confirm page), `scripts/` (kit copy), the fixture mod under `tests/`, `design/TECHNICAL.md` 5 and 6.
Constraints: no fakes beyond the human's D12: end-to-end role tests run against agentic-harness's mock harness mod (P12, S239, PR civic-tech-pioneer/agentic-harness#223, in review), which passes C5 conformance beside the kernel; build against it as it is on `slice/S239` until it merges. No real provider in any test (Human answers, watane, 2026-11-25). Polish #18-#22 may ride along where cheap.


## Sketched

### Routed from decompose (ledger watane-mods 9cbb21d, the human: "Yes, fix and route"), 2026-12-01
- S236 merges only with `basis` (F-ATT-5) in `state`/`draft`, store and C1, and the caller-voice rule in TECHNICAL 7 (sent to the build team 09:42, before review r3). `changed` is bare on the branch.
- Caller voice binds C1 to C4: the capability derives the voice from the host caller identity; `self` only from its own page; other mods and MCP agents state in their own agent voice or as a draft confirmed on the attitudes page; creator-only calls only from its own page. Into TECHNICAL of attitudes (S236), rating, ranking, deliberation, each with an adversary pass when built.
- Triage lens question (owner triage, TECHNICAL 2) settled before P5 is handed out: re-bridge per lens, or an app-derived value class voice lenses do not filter (an attitudes change).
- Ready: P12 (agentic-harness mock harness mod, passes C5 conformance beside the kernel); P6 deliberation (ST6) once P1 and P11 are done; P11 watane ready; P4 ranking builds on P3 only.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

## Waiting on the human

## Friction

## Suite time
