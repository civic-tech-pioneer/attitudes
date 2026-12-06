# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S406 attitudes: members fetch each other's batches from their followed hosts on the real watane (P18 remainder)
Sketched 2026-12-06 ~15:40 UTC by Deputy Scissors. Main line. Initiative part: collective-stack / P18 ([ledger](https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md), watane-mods 78ef05a), story ST5 (three people, each on their own watane, rate one shared backlog in rating; demo on real installs, a VM as the second machine). Part, verbatim: "P18: stage 5 as a mod, only as far as ST5 needs: a shared space of about three members, one convener, membership (invites, joins), a log per member, one participant-confirmed signed batch per member, published with P16, fetched from followed members, verified in attitudes' own code, over watane's signed-message form (P17's design owns the form; attitudes invents none), against keys P16 reads, current = newest per author, a missing or silent member shown as such." S396 and S397 built it on fakes; its fake line says "Done only on the real watane 0.1.4, with C9's tests passing there", and the fetch half needs watane P21 (`watane:host/followed-read@0.1.0`, S400, watane#447), released in watane v0.1.5-rc.1 (prerelease; the human: a deputy-cut rc is fine). Contract C9 (watane provides, attitudes consumes), its P21 tests verbatim: "a mod without the grant cannot reach a followed location; a granted mod reaches only locations of channels the person follows or was invited to". Builder Claude (rule 3: G1 and S403 Codex), reviewer Codex.
1. attitudes pins watane v0.1.5-rc.1 exactly (the release's linux sha256 1259369776a83141cc18b686af1c6f5e5117b11a8db34747877872b58cc508c2), vendors its host.wit, and imports `watane:host/followed-read@0.1.0`; the fixture hosts in `mod.toml` that only stood in for followed members go. F-SHR-5.
2. On the real watane v0.1.5-rc.1, three homes (Alice, Bob, Carol), each publishing its batch to its own static host (a test HTTPS server per member): Carol, granted followed-read and following Alice and Bob, fetches each member's newest batch from that member's location, verifies it and shows each member as shared (when), missing or silent; a forged, altered, older or wrong-author batch is refused with its reason. F-SHR-5, F-SHR-7, F-SHR-10.
3. Without the grant, or for a member Carol does not follow, no request leaves her home and the member shows as missing with the reason; withdrawing the grant stops new fetches. C9's P21 tests, on the real host.
4. The previews and fixture tests still run on watane's own preview fakes (`watane-dev` fakes `get`), so CI needs no network beyond the test servers.
- Touches: `mod.toml`, `wit/` (deps, world), `logic/` (fetch), `tests/`, `.github/workflows/` (the pin), `design/TECHNICAL.md` where it names the fetch. Interfaces: none new; C10 to rating unchanged.
- Constraints: no relay or server of attitudes' own; the batch format and its check as S397 built them. Leaves, removals, re-invites stay after ST5.
- Size: under 1,500 lines; reason: it finishes a main-line part on its real provider and is the last part before the ST5 demo. After it merges: the ST5 demo on real installs (rating, the surface).

## Done

## Deputy decisions
- 2026-12-05 (Deputy Scissors) S394 r1: accepted the test-proof risk at tests/role_mock.py:144 (any WebSocket constructor error passes as a CSP refusal; real-host replay passed) -> #110; approval view compared with main at 375/1280: one extra wrapped row at 375, just as good. undo: #110.
- 2026-12-05 Paper, S387: accepted R1.1 (static offline scan misses more URL shapes; same class as S384 R2.2) and R1.2 (runtime replay does not see WebSockets; attacker outside the threat model; nothing ships); user-sim rejection rested on R1.1; merged; polish #104.

- 2026-12-05 (Deputy Scissors) S384: sketched as a design-first slice under the size rule, on a Sonnet survey instead of a full spec-check (no Codex confirm). Undo: cheap (docs, kit, tests).

- 2026-12-03 (Deputy Scissors/Rock, rung 1) S311.1: accepted risk: if a reload fails after a successful load, the previous graph can stay visible beside the error (two events together). Record in design/TECHNICAL 6 known limits after the report. Undo: clear the graph on a failed reload.

- 2026-12-03 (Deputy Paper, S304 sketch, spec-check findings 1-2): a live refresh keeps the draft value the owner is editing, and Confirm stores what is shown (F-AGT-2 wins over F-SHW-2's live update for a field in edit); the attitudes page honours `?space=` and `#drafts` as rating's link names. Undo: cheap (page only).

- 2026-12-01 (Deputy Paper, S236 r2 Q2, reverted the same day on the human's word): D001 stands as written: a mod may declare reads of another identity's kinds, approved per space. The human: basic capabilities (rating, ranking, deliberation) do not depend on each other, to avoid cycles; higher-level capabilities compose them. "Never read each other" in the specs is too strong: a spec fix is proposed.

- 2026-12-01 (Deputy Rock, rung 2, Door C, [D001](decisions/D001-fsaf1-declare-and-grant.md)): F-SAF-1 is enforced by a `declare` call in C1 bound to the host caller identity, approved per space by the participant on the attitudes page; kinds owned by full identity; `changed` carries no space or kind. Codex and Claude agreed blind. Undo: cheap until S236 merges, costly once consumers call `declare`.

## Human answers

- **2026-12-02 ~07:50 CET, the human (relayed by the sync session): D13 (a).** "I don't see why not." A capability's own page may replay its one-click demo into a space with no live attitudes (stamped recorded, own declared roles and kinds only, no session): relax attitudes TECHNICAL 10 for that case. Ledger: collective-stack P15 (with P14, the next attitudes slice); rating, ranking and deliberation drop the D13 known limit once it lands.

## Waiting on the human

## Friction

## Suite time
