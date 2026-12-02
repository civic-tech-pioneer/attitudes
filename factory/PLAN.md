# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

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

### S273: a capability shows every attitude behind its numbers, and states a judge's verdict in a judge voice (Initiative part: collective-stack / P14)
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
