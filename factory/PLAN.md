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

### S278: a capability runs its one-click demo from its own page (collective-stack P15), and attitudes C1 upkeep

Initiative part: collective-stack / P15 (https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md), verbatim: "relax "only the owner replays" (attitudes TECHNICAL 10) for empty demo spaces: the capability that made the item may replay its recorded cassette into a space with no live attitudes, naming only its own declared roles and kinds, stamped recorded, opening no session; a space with live attitudes still needs the person on the attitudes page. With C1 contract tests the consumers run." Story ST1, ST2, ST6 (rating, ranking, deliberation drop the D13 known limit once it lands). Builds on P1, P14 (done, S273). Human answer D13 (a), 2026-12-02.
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
