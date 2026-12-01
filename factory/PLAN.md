# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S250: a role's agent sees what it is asked about (fix to P1's role pattern; unblocks rating S248 and ranking S249)

Sketched 2026-12-01 ~17:15 UTC by Deputy Paper. Builder claude (rule 4: Codex runs rating S248 and ranking S249, both large; this small fix guards a slice in flight and goes faster beside them), reviewer codex. Smaller than the size rule: it unblocks a slice in flight. Protects *core*.
Finding (rating S248, BLOCKED 5fb2c3b0): `run-role` starts the role's session with only the item id as its text (`logic/src/lib.rs:358`, `[{"type":"text","text":item}]`), so a rater cannot see the scale, the entry or the dimension it must rate (rating F-AGT-1, ranking F-AGT-1: the blind ask shows the criterion and the entry or pair, nothing else).
Outcomes:
1. `run-role` sends the role's session the item subject's stored type, title and body (and its refs' titles where the item's refs name other subjects, so a ranking pair item shows both entries), and nothing else from the store: never another attitude, score or author. The capability writes the blind ask into the item subject it made.
2. Access stays as it is: the item must be in a space and kind the calling capability may read (C1, F-SAF-1); a refused item starts no session. A test shows a role on an item of another identity's kind is refused as before.
3. design/TECHNICAL.md's role section says what the session receives; C1's text in the ledger needs no change ("starts a tool-less session with a text block naming the item" becomes "... with the item's stored title and body"): the deputy asks decompose to record it.
Touches: `logic/src/lib.rs` (run-role), `logic/src/roles.rs`, its tests, design/TECHNICAL.md (role section). Interfaces: none changed in signature; what a role session receives (C1 role pattern) widens to the item's own text.
Constraints: no new call; no attitude values in the ask; the oracle and conformance suites keep passing.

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

## Waiting on the human

## Friction

## Suite time
