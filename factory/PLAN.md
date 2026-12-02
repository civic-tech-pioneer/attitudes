# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S282: a read costs what it reads (attitudes#35), so a 30-item board keeps working

Sketched 2026-12-02 by Deputy Scissors. Builder codex, reviewer claude. Main line: ST3 (triage, rank 3 in collective-stack) cannot run its 30-item demo until this lands (triage S275 was cut at r2 on it: a board's get runs out of fuel after ~10 ratings, and a second board in the same home fails with no ratings). spec-check 2f0d0e7 (S278 changed TECHNICAL 6, 7, 10 since; this slice changes the storage section only).
Outcomes:
1. The fuel of `get` and of a batch read of N subjects grows with what it returns, not with the whole store: a test fills a home with many spaces and thousands of attitudes and shows the same read costs about the same before and after (numbers in the PR).
2. Triage's scenario holds on the real host: with attitudes from this branch, Alice's 30-item plan, 10+ rated and confirmed items and a few comparisons, and a second board in another space, every triage `get` succeeds (triage S275's `regress_S275_get_after_session.py` and `regress_S275_second_board_opens.py`, run against this branch, or the same steps scripted here).
3. Writes stay correct under the new layout: every existing C1 contract test, conformance and the agg tests pass unchanged; revocation and withdrawal still remove what they must; a store written before the slice is read (migration, tested) or the PR says why none is needed (TECHNICAL: no space holds real data yet).
4. design/TECHNICAL.md says how the store is laid out and what a read costs; #35 closes.
Touches: `logic/` (store), `tests/`, `attitudes-agg/` only if its reads change, design/TECHNICAL.md storage. Not `ui-kit/`, `ui-src/`, `ui/` (S262 in flight). Interfaces: C1 unchanged (no WIT change); the on-disk layout changes, so the foreman's first task is its design, written in TECHNICAL before code depends on it.
Constraints: no new capability calls; keep the host's state API as watane provides it (sharding over keys, not a new host feature). If the host makes this impossible, BLOCKED with the evidence.

### S262: the attitudes pages and kit in Drift, the house style (the human, 2026-12-01)

Sketched 2026-12-01 by the attitudes Drift session (deputy role for this slice). Builder claude, reviewer codex. Smaller than the size rule: the human asked for Drift across the app and all mods now, and the kit is the look rating, ranking and deliberation copy. Protects *polish*. `deputy compares` against the Drift design page (https://claude.ai/artifact/KfVzrKiC8cWELAt39CW1zD) and system (https://claude.ai/artifact/RYuTQRvgF9VC58Z6zjaZ5w).
Outcomes:
1. Every view of the attitudes page (owner, access, demo replay, the kit's attitude table, lens, worklist, inside view, provenance) shows Drift in light and dark: aurora ground, glass cards with lit edge and glow, 12 px cards, 8 px controls, Geist text, Space Mono numbers and labels, one primary action per view. Light and dark screenshots of each view are in the PR.
2. A contrast test (Vitest, beside the kit) checks every text/background and control-edge pair of the kit's tokens, the agent voice and split colours included, at WCAG 2.2 AA in both themes (text 4.5:1, edges 3:1), and fails when one drops.
3. Voice marks keep their shape (round person, dashed square agent); focus is visible; targets are at least 32 px; reduced motion and reduced transparency fall back as Drift does; nothing draws the watane app's consent look.
4. Fonts are Geist and Space Mono only, same-origin `@font-face` with their OFL texts, copied from watane `dev/template/ui/fonts/`; Inter and Space Grotesk files are gone; `ui/` is rebuilt (never hand-edited) and `./check.sh` is green.
Touches: `ui-kit/src/` (tokens.css, fonts), `ui-src/src/` (styles.css, kit/), `ui/` (rebuilt). Interfaces: the kit's `--kit-*` token names stay (siblings copy the kit); none of logic or WIT.
Constraints: source of Drift is watane `dev/template/ui/drift.css` and `fonts/` at PR #322 (merged before build). Map `--kit-*` onto Drift values rather than renaming. design/TECHNICAL 6 already says this (this plan PR). No CDN, no inline script.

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

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
