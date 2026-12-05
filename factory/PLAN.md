# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S396 attitudes: design of sharing a space between three people (stage 5, P18 design half)
Sketched 2026-12-05 12:55 UTC by Deputy Paper. Main line. Initiative part: collective-stack / P18 ([ledger](https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md), ST5: three people, each on their own watane, rate one shared backlog in rating; each sees every member's ratings, the aggregate and the split, a member who has not shared shown as missing; demo on rating's page on real installs, each member publishing to a static host of their choice). A **design slice** first, as watane's S368 and S372 were: the batch that members publish is a wire format other installs read (Door C), so it is settled and reviewed before code. The build slice follows from it. Builder Claude (rule 3: S395 Codex, S391 Codex), reviewer Codex. The human (2026-12-05): "real progress, not busywork"; start P18 now on watane's fakes (FAKES-AHEAD yes).
Part, verbatim: "P18: stage 5 as a mod, only as far as ST5 needs: a shared space of about three members, one convener, membership (invites, joins), a log per member, one participant-confirmed signed batch per member, published with P16, fetched from followed members, verified in attitudes' own code, over watane's signed-message form (P17's design owns the form; attitudes invents none), against keys P16 reads, current = newest per author, a missing or silent member shown as such. Leaves, removals, re-invites and lenses over remote authors come after ST5. Agent voices in a shared space are not needed (Q2 stays open)". Fake, verbatim from the ledger: watane's own preview and Harness fakes (`identity-sign` from explicit test data, the followed-keys fixture, the preview's disposable picked folder), with interface names exactly `watane:host/identity-sign@0.1.0`, `watane:host/followed-keys@0.1.0`, `watane:host/picked-folder@0.1.0`; the batch is a plain file in the picked folder, published to the member's static host (no W4); done only on the real watane 0.1.4 with C9's tests passing there.
Contracts, verbatim. C9 (watane provides, attitudes consumes): "Need-level only, the watane deputy designs it: P16 (granted folder read/write, granted network write, granted read of followed channels' keys) and P17 (sign bytes after an in-app confirmation, purpose-labelled; read own public key). No statement format in the host"; tests: "watane contract tests on two fixture mods: a mod without the grant is refused; the folder and keys a granted mod reads are the ones the person chose; a signature is made only after the confirmation and verifies against the read public key". C10 (attitudes provides, rating P20 consumes): "Need-level only, the attitudes deputy designs it as a C1 extension: shared space, membership, members' current attitudes with real authors, silent members, changed events"; rating's needs (D20): the members with whether and when each shared, a missing or silent member marked; every sharing member's current ratings, newest by author, with author, voice, basis, state and provenance, verified before rating sees them; the same aggregate and lens contract over the members, equal to the last digit on every install; a person states as themselves and shares in one participant confirmation, and rating hears when a member's new batch arrives; the scale and its entries reach every member, also one who joins later.
1. `design/sharing/DESIGN.md` (a record) designs stage 5 for ST5: the space, convener, invite and join; the per-member log and the batch (its bytes, the purpose label it is signed under, how it names its space, author and order); publishing it as a file in the granted folder for the member's static host; fetching from followed members' locations; checking each batch over watane's form against the member's followed key; current = newest per author; a silent member; what a preview and contract tests use (watane's fakes, by the exact interface names). It takes watane's P17 form from `slice/S390` (civic-tech-pioneer/watane PR #429: log 4.4 `watane/mod-sign/1`, asker, purpose, bytes) and the folder from watane `spec/design/grants/FOLDER.md`; it invents no signature form.
2. C10 as WIT, a C1 extension, by name with its contract tests (members and their shared state; members' current attitudes; changed events on a new batch; the share call that asks for one confirmation), checked against rating's D20 needs line by line.
3. The security test against design/TECHNICAL.md 10: a forged, replayed, reordered or foreign-space batch; a member impersonating another; a static host that serves stale or altered files; each "yes" named, each limit proposed for "Not protected".
4. The spec edits as a proposal diff `design/sharing/SPEC.diff`: new FUNCTIONAL ids for stage 5, TECHNICAL 8 rewritten from the W1 to W4 asks to the P16/P17 interfaces as built or designed (no W4), Q3 and Q4 as decided, Q6 brought in line with the human's later word that checking is the mod's (ledger, 2026-12-04).
- Touches: `design/sharing/` only (new). Not `design/TECHNICAL.md`, `design/FUNCTIONAL.md` or any code: S394 edits TECHNICAL 10; the build slice applies the diff after S394 merges.
- spec-check: not run before this sketch (the slice's output is the spec diff; the reviewer checks it against the chain, as for watane's S372).
- Leaves out: leaves, removals, re-invites, lenses over remote authors, agent voices in a shared space (Q2), any rating code (P20 waits on P18).

### S394 attitudes: approve what a mod asked for in one click, and S387 polish (upkeep lane; #105, #104)
Sketched 2026-12-05 11:40 UTC by Deputy Rock. Builder Claude (rule 3: S392, S393 Codex), reviewer Codex. Upkeep: exempt from the size rule; no spec-check (no requirement changes). Protects: core (1), polish (2, 3).
1. core: on the Attitudes page, a mod's request can be granted in one click: "Approve all requested" grants exactly the kinds that mod requested and no other; the per-kind boxes stay for a partial grant; nothing is granted before the click. Seen by the human on 2026-12-05: local/deliberation's 16 kinds took 16 ticks (#105).
2. polish: the worklist guidance has its test; the old "Enter an item ID" line hides when the hint shows, and the hint shows only when a listed role's item kind matches the typed id; the offline scanner test asserts "remote reference" in stderr (#104 P1.1 to P1.3).
3. polish: design/TECHNICAL.md: the offline heuristic note moves to section 10 beside F-SAF, without the false "aborts every non-local request" (WebSockets); R2.1 gets a unique id citing W6.4; the accepted R1.1 (static scan shapes) and R1.2 (WebSocket not checked by the runtime replay) are recorded there, or R1.2 fixed cheaply with page.on('websocket') (#104 P1.4, P1.5).
- Touches: ui-src/src (App, the grant view, tests), ui/ (built), tests/ (offline scanner test, role mock), design/TECHNICAL.md. Not the shared kit's files, so the kit copies in other projects stay in sync. Interfaces: none change (the grant is the existing call, once per kind or in one batch of the same calls). Fixes #105, #104.
- `deputy compares` the Attitudes approval view at 375 and 1280 px against main.


## Done

## Deputy decisions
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
