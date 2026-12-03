# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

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

## Sketched

## Done

## Deputy decisions

- 2026-12-03 (Deputy Paper, S304 sketch, spec-check findings 1-2): a live refresh keeps the draft value the owner is editing, and Confirm stores what is shown (F-AGT-2 wins over F-SHW-2's live update for a field in edit); the attitudes page honours `?space=` and `#drafts` as rating's link names. Undo: cheap (page only).

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
