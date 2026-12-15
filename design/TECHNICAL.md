# Attitudes: technical

How the attitude layer does what `FUNCTIONAL.md` says. Interface names are
proposals until the mod is adopted; section 9 holds the open questions.

## 1. Two parts

- **The mod** `attitudes`: the store of subjects and attitudes per space,
  drafts, lenses, worklist claims, `changed` events, and later sharing. One
  instance per home; capabilities call it.
- **The crate** `attitudes-agg`: the aggregate contract, the recompute
  engine and the test oracle. Each capability mod copies its source into `logic/src/attitudes_agg/`
  from a named attitudes commit and computes its own aggregates from what it
  reads. `scripts/copy-agg.py <commit> <consumer>` writes the copy;
  `--check` verifies it against that commit in CI, using the pinned Git blob
  when a squash merge has removed the pre-merge source commit. On that fallback,
  the script compares the pinned source blob with the current tree; the header's
  commit is provenance text only.
  Consumers pin a commit reachable from `main`; the blob fallback serves this
  repository's own pre-merge pin while its source blob remains in the tree.
  Watane mods cannot link
  local crates outside watane-dev's allowlist, so the source is copied
  verbatim with a checked origin commit.

```
capability mods ── draft/state/read ──► attitudes (store, lenses, events)
      │ checked source copy
      └── attitudes-agg (contract; recompute engine; later the incremental one)
```

## 2. Subjects

| Field | Meaning |
|---|---|
| `id` | `<type>:<key>`; the key is a content hash where two authors must meet on one subject (a claim's canonical text), else random |
| `type` | owned by one capability: `item`, `rating.dimension`, `deliberation.claim`, `deliberation.edge`, … |
| `title`, `body` | text, at most 1 KiB and 8 KiB |
| `refs` | other subject ids, ordered (an edge's source and target, a comparison's pair) |
| `origin` | the capability and space that made it |

A subject is immutable. A changed title is a new attitude of kind
`subject.title` by its author, so wording disagreements stay visible.

The store uses host state keys. `attitudes-v2-subject:<encoded id>` holds one immutable subject; `attitudes-v2-space:<encoded space>` holds that space's subjects, logs and claims; `attitudes-v2-access` holds grants, declarations, roles and the sequence counter. Short names use `h:` plus hex UTF-8 bytes; long names use `d:` plus a fixed-size digest and prefix, so the two forms cannot alias and every subject or space key, including its tag, is at most 1024 bytes. A write refuses duplicate keys, and a subject read verifies the stored id matches the requested id. A read of one subject fetches its own key, then access metadata when required; a space read fetches its space key and access metadata. Existing `attitudes-v1` homes remain readable until their first write creates the read keys. The v1 value remains the write source and is refreshed by each write.

Known limit: a space read (`current`, `history`, `drafts`, `claims`) costs the whole space; per-subject log shards are a later slice. Reads do not pay for attitude data of other spaces, though access metadata still spans all spaces. A one-subject `get` reads only its subject shard in v2 homes; the first read in a v1 home still scans the v1 store.

R1.2 accepted risk: the v1 JSON write source remains limited to 4 MiB and JSON number arrays expand byte values about 3–4 times. A write refreshes one key per subject, one per space, and the v1 and access keys, so its work still grows with the whole store. The v1 and v2 copies roughly double stored bytes (0.80 MB versus 1.72 MB for a 20-space measured home). A later storage slice must remove this write limit.

## 3. Attitudes

| Field | Meaning |
|---|---|
| `author` | participant key behind the attitude: `self` in a local space; the member's public key in a shared space (8.5) |
| `voice` | `self` for the attitudes page, `agent:<full capability mod identity>` for a direct capability call, or `agent:<identity>/<role>/<profile>` for a role; external agents call the capability's interface |
| `subject` | a subject id |
| `kind` | canonical `<full caller identity>#<capability>.<name>`; the latter part is its presentation. The full identity owns a kind it declares for writing, so two publishers with the same slug keep distinct kinds |
| `value` | CBOR, at most 4 KiB, validated by the kind's capability; numbers are integers (per-mille, milli-points) so every home computes the same |
| `basis` | `opinion` or `assessment` (F-ATT-5) |
| `prov` | authenticated caller identity and actual space stamped by attitudes; caller-supplied source refs (subject ids, transcript lines, another capability's aggregate an app read) only explain the attitude and confer no authority |
| `seq` | the position in the author's own log |
| `state` | `stated`, or `draft` (an agent's proposal in its participant's name) |

The subject origin is stamped with the authenticated caller identity and actual space. A caller-supplied origin or provenance identity never authorizes a call.

Current attitude = the newest `stated` per (author, voice, subject, kind).
Each author's log is totally ordered, so there is no merge rule and no
conflict: disagreement between authors is the data.

## 4. The aggregate contract (L2)

```
Aggregate<In, Out>:
  name, version              // a change of arithmetic is a new version, as ComputeNet's ai:…-1 raters
  reads: kinds and subject types
  fn(attitudes: current, lens, inputs: other aggregates of the same capability) -> Out   // pure, deterministic
```

- **Batch equals incremental.** For every time t, an engine's output equals
  `fn` over the current attitudes at t. The recompute engine is `fn` itself
  and is the oracle; any other engine is tested against it on seeded
  random logs, as ComputeNet tested incremental against batch.
- **A DAG between aggregates,** inside one capability (F-AGG-4). Cycles
  exist only inside one aggregate (deliberation's argument cycles) and must
  quiesce there. No capability links another capability's crate.
- **Lenses are parameters,** never stored state: `{voices: people | agents
  | both, basis: opinion | assessment | both, weights per author or voice,
  dropped authors}`. Weights are integer per mille: 1000 is neutral, zero
  excludes, a voice weight takes precedence over an author weight. The reader's
  lens is private storage.
- **Worklists are aggregates** with output `[(subject, need, reason,
  priority)]`, with priority as integer per mille, so they obey the same
  contract and tests.

The crate API and seeded oracle are documented in `attitudes-agg/README.md`. A capability resolves subject types through C1 `get` when converting `current` records to aggregate inputs. The result carries its contributing attitude IDs and lens. A candidate engine implements `Engine` and must match `Recompute` at every prefix of a seeded state/retract log. `seeded_log` takes the consumer's own kind and subject type; consumers run `oracle` over that log and their own definitions and lenses.

The incremental engine is ComputeNet's (`../computenet-next`: signed deltas
with time and frontiers, cells, regions). These aggregates become its
stacked application: its acceptance scenarios are this contract's.

## 5. Roles

A role is a profile on the agent layer (`../agentic-harness`) plus:
which worklist it takes from, which kinds it may write, and whether it
states in its own voice or drafts. A capability ships its roles; the
participant enables each per space. A role states with the basis its
capability gives it: a judge role states assessments. Roles claim worklist items
(`F-WRK-3`), so two roles and a person do not do the same work.

A capability declares a role with a stable name, the participant-approved
harness profile name, its worklist and item kinds, its output kind, basis, and
`stated` or `draft` mode. The declaration is limited to kinds already declared
by that capability: the worklist is in both its reads and writes. Role and
profile names are 1–64 byte ASCII slugs, beginning with a letter or digit and
followed by letters, digits, `.`, `_` or `-`. A declaration also calls the agent layer's `check` with the
profile, so attitudes is listed there as a client the participant can allow it to before the role
first runs; its refusals are left to the run. A changed declaration clears
that role's enablement in every space; an in-flight session keeps the role
declaration it started with. The attitudes page enables the role for one space; the
ordinary C1 read and write grants still apply. The capability asks attitudes to run one enabled role on an item through
`api.role-turn-detailed(space, name, item, ttl)`; the earlier `api.role-turn`
remains available with its three-case failure type. Both calls share the same
turn implementation. Attitudes checks the item's stored
space and kind, the active claims, the role's enablement, and the caller's
approved read and write kinds before opening a C5 turn. It saves and commits
its claim, with a `changed` event, before awaiting the tool-less
`mods:agent@0.2.0/sessions.role-turn(key, profile, text)` call. The ask is the
compact JSON object `{"body","refs","title","type"}` (keys sorted): the
item subject's stored body, title and kind, and for each subject its refs
name, in order, that subject's `{"title","type"}`, so a pair item shows
both entries. It carries nothing else from the store: no id, attitude,
score, voice, author or claim. The capability writes the blind ask into the
item subject it makes. An unreadable ref refuses the turn before C5 starts.

The awaited C5 result contains the answer and its session id. Attitudes
accepts the message text trimmed, or the bytes of a JSON byte array used by
scripted turns; an empty or oversized answer fails. It rechecks the live
claim, role enablement and grants after the wait, then writes the answer in
`agent:<identity>/<role>/<profile>` voice with the role's basis and mode and
`session:<id>` provenance. Once C5 returns an answer, attitudes calls C5 `delete` on its session before checking cancellation again, including when later validation or the final write fails. A failed delete does not change the stated attitude or returned id. Provenance may name a session already freed; the key result remains available to a repeated key. If C5 later reuses an id, provenance may instead name a later session. On `session-limit`, attitudes lists its owner-scoped C5 role sessions, deletes those with an `idle` turn state, leaves `running` turns untouched, and retries the role turn once. It waits up to three seconds for a dropped turn to settle when fewer than 64 C1 turns are live. A failed list or delete can leave the cap full. `role-turn-detailed` returns that attitude id, or the
closed `role-failure-detailed` case `claim-held`, `session-limit`, `refused`,
`unavailable` or `failed`. An active claim held by another live role turn on
that item returns `claim-held` before a new claim is written or C5 is called,
provided the caller can read the claim's worklist. A person's claim, an older
role claim without a live instance marker, or a role claim whose worklist the
caller cannot read returns `refused`; the first turn and its answer are
untouched. The original `role-turn` maps `claim-held` to `refused` and
`session-limit` to `unavailable`, preserving its original three-case WIT type
for compiled consumers. C5's `not-allowed` and `refused` map to `refused`. An
`unavailable` payload whose leading code is exactly `session-limit:` maps to
`session-limit`; every other `unavailable` payload stays `unavailable`,
including one with that text later in the payload. This label trusts C5's
leading code: upstream text at the start of C5's payload could relabel an
`unavailable` result, but cannot change a claim, grant or write. The prose
after the leading code is free. C5's `failed` and `unreadable` map to `failed`.
Local validation and grant refusal
map to `refused`; storage and invalid answers map to `failed`. Dropping the
call signals cancellation to C5; attitudes ends the wait and marks that
turn dead in instance memory without a host write. Each role claim records
the instance nonce and turn key. This depends on watane C2 keeping one live
instance per mod: its in-memory live-turn set is authoritative for that
instance. A live `claims` read or claim attempt treats a claim as released if
its instance is gone or its turn is dead; a claim write also prunes stale
claim records. A successful turn or observed failure removes
its claim after the final write. `relay-role` remains separate and unchanged in meaning.
Not protected A1.1 (S540 r1): a C5 `delete` that never returns holds a cancelled role turn's claim live until its TTL; the delete await is not raced against `on-cancel`.
Not protected A1.2 (S540 r1): after deletion, `session:<id>` provenance could refer to a later, different session if C5 reuses that id. Attitudes never opens a session from provenance.

A capability that relays an assessment from
another capability (a C8 judge verdict) calls `relay-role(space, name, item,
value, request)` instead: the same checks as completion (the role declared by
the caller and enabled in the space, its kinds approved, the item in the space
and of the role's item kind), the same `agent:<identity>/<role>/<profile>` voice,
basis and mode, and provenance source `relay:<request>`, where `request` is the
relay's request id (1–256 bytes, no control or format characters). It takes
and releases no claim and opens no session. The harness profile remains under the
participant's separate harness approval; enabling a role in attitudes does
not create that approval.

A claim excludes another role or person from that item across worklists. A
claim's TTL is 1–3,600,000 milliseconds (one hour); longer requests are
refused, and older claims beyond that horizon are inactive. The caller must
choose a TTL that covers the agent's answer time; an answer after expiry is
refused. Disabling a role
releases its claims in that space and prevents a waiting turn from stating;
a pre-redeclare turn may finish under its saved declaration only while enabled.
Withdrawal clears the capability's claims in that space; removal clears all its claims.

S493 closes R5.1 and R5.2: the claim is committed before the one awaited C5
turn, and no transcript page is read for its answer.
Known limit R5.3: if the host clock steps backward by more than the TTL,
another role can take an item while its prior claim is still active.
Known limit R5.4: a changed re-declaration disables a role but retains its
claims. Those items can block people and other roles for up to the claim TTL
(at most one hour), unless the owner disables the role.
Known limit R5.5: capability replay ignores active claims, so it may seed an
item another role has claimed in an otherwise empty demo space; the result
remains labelled `recorded`.
S507 closes R5.6 (#132): on watane v0.1.5-rc.9, the host resolves
`caller.on-cancel()` but refuses state writes from that cancelled task.
Instance memory records the dead turn; the real-host `tests/role_mock.py`
drop probe runs in the default gate and checks immediate claims and retry.
Older role claims without an instance marker retain their TTL backstop.
Known limit A1.1: a host read refusal before finalization can turn a successful
turn into `failed` and leave a stale claim record until a later
claim write prunes it; its finished turn no longer blocks a taker.
Known limit A1.2: if a final commit conflicts, the host keeps its per-commit
byte count, and state exceeds about 8 MiB, a second full save may fail and
leave a stale record; its finished turn no longer blocks a taker.
Known limit S511 A1.1: after a failed signed-batch commit on rc.9, the
call's staged state could conceivably commit later over a concurrent write;
the validator's probe did not observe staged writes after that failure.
A1.3 is resolved without a cancelled-task write: that task marks its turn
dead in memory. The stale record stays stored until a later claim
write prunes it. It stops blocking a taker at once when its turn is dead or
its instance is gone, and at its TTL otherwise.
A dropped turn sends no `changed` event: the cancelled task cannot call the
host, and its in-memory release is seen by a live `claims` read or claim
attempt. The page next refreshes on another change or a manual load.
The final write preflights the host's 4 MiB per-value limit. It does not
preflight the 16 MiB per-commit total, which counts keys and values; the host
can refuse a save near that limit.

## 6. Pages

### Worklist pattern

Each capability owns its worklist aggregate; attitudes owns the claim store,
not a worklist. A capability page keeps its list visible beside the active
work area, and above it at phone width. The page and a role ask the same
capability for the same space and lens. A taker view may mark which rows that
taker may take or has taken, but must preserve the shared rows and order.
Each row retains its item identity, need, reason and priority. Taking a row
claims its item through C1 in place; it does not navigate away. The row stays
visible to others, marked taken, and becomes available again after the claim
lapses. A failed claim leaves the row visible and reports the error beside it.
Roles skip active claims and still require participant enablement and grants.
This realizes F-WRK-2, F-WRK-3, F-WRK-4 and F-SHW-5.

The attitudes owner page calls C1 `api.claim` directly for a demo item from
an enabled role in the loaded space; `role-turn` holds a role's claim
across its awaited C5 answer (section 5). The page reads `claims(space)` to mark active rows
taken. A capability page takes through its own capability, which calls C1 as
itself. Door C: rating and ranking decide that interface when their worklist
asides are wired; no C2/C3 claim signature is fixed here.

Known limit W6.1: `claims` does not identify the human claimer separately,
so a taken row does not name who took it.
Known limit W6.2: after a plain reload the owner page can offer a typed demo
item from another space if an enabled role matches its kind. Take then fails
beside the row and stores no claim.
Known limit W6.3 (S387): disabling the matching role hides a demo row even
while the person's claim is active. C1 does not identify a human claimer
separately (W6.1), so the page cannot safely restore that row as theirs.
Known limit W6.4 (S387; section 10, R2.4): when several enabled roles match a
demo item's kind, the owner page picks the first role in identity order, which
can belong to another capability. Its worklist then receives the owner's demo
claim.
When a typed demo item's kind belongs to a listed role but no matching role is
enabled, the owner page's worklist says to enable a matching role (S394); for
a kind no listed role has, it keeps asking for an item ID from a listed role.

Rating and ranking's copied kit pins the pre-S384 index component.
`copy-ui-kit.py --check` accepts only that exact prior Git blob for those two
consumers, or the current source, so drift fails. Remove this legacy pin in
the rating and ranking worklist wiring slices when each copies the current kit.

- **One kit.** A shared UI kit (tokens, components for subjects, authors
  and voices, lens switch, worklist, provenance popover, the inside view)
  lives in this repository and is copied into each capability's `ui/` at
  build, the way `wit/deps` is. A watane page calls only its own mod's
  logic and cannot embed another mod's page (`spec/FUNCTIONAL.md` F-RUN-4),
  so an app such as triage combines capabilities by rendering the kit's
  components over data it reads through their interfaces.
  The kit's parts for numbers and marks (S311): `AggregateValue` shows a
  number, glides from its previous reading (none under reduced motion) and,
  given the rows behind it, opens them in the attitude table (F-SHW-2,
  F-SHW-3); `Legend` is a keyboard-closable disclosure of the voice marks,
  basis and state, to which a capability appends its own entries (F-SHW-7);
  `AttitudeTable` sorts by author when asked (F-ATT-4); `InsideView` draws a
  page's aggregates as a graph, layered by read depth, with the kinds that are
  not aggregates as inputs, selectable nodes, and a dot that carries each
  newly arrived attitude along its edge (F-SHW-6). New props are optional, so
  capability copies keep compiling.
- **Inside view (attitudes page).** The attitudes page holds no capability's
  aggregates, so its inside view draws the attitude layer's own over C1
  `current` of every declared kind: per kind, the count of current stated
  attitudes under the lens; per owning capability (the identity before `#`),
  the sum of its kind nodes; and the space, the sum of the capability nodes.
  A capability's page embeds the kit's `InsideView` with its own aggregates.
  One lens switch applies to the graph, a selected node's attitudes and the
  list of every stated attitude in the space, sortable by author. An
  attitude new since the last load of the same space flows into its kind's
  node; the first load of a space flows nothing.
  Realises: F-ATT-4, F-AGG-2, F-AGG-3, F-SHW-4, F-SHW-6.
- **Management and use.** Each capability's page lists its objects, opens
  each to its subjects and stored attitudes (the kit's attitude table, with
  author, voice, basis, state, provenance, history), governs it and states
  every kind (F-APP-1 to F-APP-5). It calls only the capability's own
  interface, so it proves the interface does all it claims.
- **Design first.** Each page gets a design brief and canvas before its
  build slice, as watane's own UIs do (`spec/design/`), and is checked
  against it.
  The canvas: ["Collective capabilities"](https://claude.ai/artifact/C4BjPjTToba2GCiY6XLvBm),
  with the kit and the rating, ranking and deliberation pages (2026-11-30).
- **Look: Drift.** The kit and every page use Drift, the house style of
  watane and its mods (watane `spec/FUNCTIONAL.md` 2.12, F-LOOK-1 to
  F-LOOK-4; the mod template's `ui/drift.css`). The kit's `tokens.css` holds
  Drift's tokens and its fonts, Geist for text and Space Mono for numbers
  and labels, bundled as same-origin `@font-face` with their OFL texts. The
  `--kit-*` names stay and take Drift's values in light and dark; the agent
  voice and the split colours derive from Drift and pass WCAG 2.2 AA in both
  themes, checked by a contrast test. A voice mark keeps its shape (round
  person, dashed square agent): never colour alone. Kept from Drift: 32 px
  targets, visible focus, reduced motion and transparency fallbacks, one
  primary action per view, undo over confirm. Never the app's consent look
  (solid surface, ink double ring, mono consent mark). Decided by the human,
  2026-12-01.
- **Stack.** The kit and the pages are SolidJS built with Vite, as
  ComputeNet's agora UI; each page's `ui/` holds the built bundle. Decided
  by the human, 2026-11-30.
- **Demo seed.** Each capability ships a seed: subjects, a short script of
  role runs, and a recorded cassette of agent answers, so the demo also
  runs in a preview with no agent plan (`spec/FUNCTIONAL.md` F-MAKE-4).
  A capability's page calls `api.replay` for an item it made, using its own
  enabled, declared role in a space with no live attitude. Here, a live
  attitude is a log entry that C1 did not stamp as `recorded` through role
  replay, including drafts and retractions, regardless of a caller-supplied
  source. C1 checks the same
  read and write grants as `role-turn`, stamps `recorded`, and opens no
  session. Once a live attitude arrives, capability replay is refused.
  Separately, the owner may mark a space as a demo space. The owner page then
  lets the participant pick the capability's shipped cassette file and enter
  the id of an item that capability made in the space. The page replays the
  cassette through C1, which accepts it only in that
  space, checks the role and item, and stamps `recorded` provenance. Replay
  never opens a harness session. Known limit: the owner page shows the demo
  mark this browser set; another browser or cleared storage may display a
  different mark until the owner sets it there.
- **Live.** Pages listen to `changed` and recompute; aggregates carry their
  previous value so the page can animate the difference.
  The owner page keeps a local edit by draft id during refresh. It compares the
  incoming draft with the snapshot taken when editing began; if the stored draft
  changed, it flags the edit and disables confirmation until the owner loads the space again.
  `owner.confirm` receives the bytes shown in the edit box.
  Edits belong to the space whose list is shown; loading another space discards them. Drop of a
  draft the host no longer holds (`draft_missing`) removes its card. While an owner action runs,
  its button stays focusable (`aria-disabled`) and the others are disabled; after Confirm or Drop,
  focus moves to the next draft, or to the drafts heading when none is left. A draft's header
  names its role; the voice id sits under Technical details.
  Realises: F-AGT-2, F-AGT-3, F-SHW-2.
  The page reads `?space=` on entry and scrolls to `#drafts` once, after its first successful load.
  A linked space containing Unicode control (Cc) or format (Cf) characters is rejected before loading;
  a space the owner types themselves is unaffected. If the linked space cannot be loaded,
  the page explains the fallback and loads `default` once. Later load failures report an error.
  A linked space that loads with no drafts and no history (`history` over every declared kind)
  gets a note that it has nothing in it yet.
  Realises: F-AGT-3, F-SHW-2.
  The owner page lists each current self-authored attitude with a Retract control, including self-voice statements, direct agent-voice statements, role statements, and confirmed agent drafts. The control calls `owner.retract(space, id)`, which accepts only the page caller and an exact current self-authored attitude id. It appends a retraction for that attitude's voice and emits `changed`; a stale or foreign id returns `attitude_missing`. The existing capability `api.retract` voice check is unchanged.
  After a successful Retract, focus moves to the next displayed Retract control, else the previous one, else the attitudes heading. On failure it stays on the pressed control. For 300 ms after focus moves by itself, an Enter or Space on the newly focused Retract is ignored, so a fast double press retracts one attitude. A `changed` refresh preserves surviving row controls and their focus; when the focused row's attitude is replaced from outside, focus moves to its replacement (same subject, kind and voice), else to the control at its place. The outcome of a Retract shows beside the list, after "Sort by author" (a toggle with `aria-pressed`): "Attitude retracted.", or an error in plain words.
  The owner list uses cards so Retract stays in view at narrow widths. Each card shows its subject title and id, kind, author and voice on one line, basis, state, value and provenance; its Retract names the kind, subject and voice. The kind is its short label unless another kind on the list has the same short label; then both show in full. The value reads "Value (bytes)": its bytes in decimal, separated by spaces, without zero padding (the draft editor shows hex). Ids shown in full (subject ids, the selected node's heading) break only between their parts, after `:`, `/` or `#`; never inside a part, not even at a hyphen, at any width. Known limit: the owner's list shows no attitude history. The kit copy stays unchanged for consumers.
  A consumer links to `?space=<encoded-space>&subject=<encoded-subject-id>&kind=<encoded-kind>` (standard URL query encoding). After loading, the owner page scrolls to and highlights the current attitude for that subject and kind, with the whole highlight in view, and focuses its card, so its Retract is the next Tab stop. A subject and kind with several current voice rows highlights each matching row. When no current row matches, it shows the one-line note in view under the attitudes heading; after the owner retracts the linked attitude the note reads "You retracted it.". A link that names only a subject or only a kind gets a one-line note and no highlight. The existing `#drafts` link remains valid.
  Realises: F-ATT-2, F-APP-4.

## 7. The interface

`mods:attitudes@0.2.0` exports async functions from `api`, `owner` and
`sharing`; the `changes.changed` outlet is async and returns the host's
`result<_, code>`. Its event still carries no space or kind. Other C1 calls
retain their values, errors, grants and source guarantee. `run-role` and
`complete-role` are replaced by the awaited turn functions of section 5.
Host state refusal or conflict is returned as `state_unavailable` by calls
that expose string errors; `role-turn` and `role-turn-detailed` report `failed`
instead. The error is retained rather than ignored. `role-turn-detailed` has
the five failure cases in section 5; `role-turn` retains its original three,
mapping `claim-held` to `refused` and `session-limit` to `unavailable`.
Writing C1 `api` and `owner` calls, including shared-ingest `owner.offer`,
and `sharing.refresh` commit before returning their result. Signed-batch
calls and both role turn functions follow the separate rules in sections 8.3 and 5.
On a host state conflict, these ordinary writes reload
and revalidate the operation against current state up to three attempts, so
overlapping writes do not lose either update. Watane `spec/TECHNICAL.md`'s
state-commit rule drops a conflicted transaction before the retry reads again.
An exhausted retry returns `state_unavailable` through C1's result.
Known verification limit S522 A1.1: watane rc.9 runs calls to this mod one at
a time, so the real-host overlap is unverified until deliberation S463's rc.10
repro runs after this slice merges. Its two-key grant and data recheck relies
on one host transaction snapshot and conflict checks on both keys (S522 A2.2).
Known limit S522 A1.2: a refused commit or a partially staged failed save
might later persist its staged state, the same
class as the S511 A1.1 limit in section 5.

`attitudes.wit` is the C1 interface. A capability calls `api`; the participant uses
`owner` from the attitudes page.

- `declare(reads: list<kind>, writes: list<kind>)` stores proposed kinds under
  `watane:host/caller.identity()`. No identity argument is accepted and a
  declaration grants nothing. A write kind has that exact identity as its owner.
  A declaration has at most 128 total read and write entries, each at most
  256 bytes; control and format characters are invalid in kinds. A capability
  may declare reads of any kind; approval still applies per identity and space
  (D001).
  R1.1 accepted risk under F-SAF-1: a later mod or update using the same
  `local/<slug>` or `<publisher>/<slug>` identity inherits its existing
  approvals and agent voice.
- The attitudes page calls `owner.access(space)`, `owner.approve(space,
  identity, reads, writes)`, `owner.withdraw(space, identity)` and
  `owner.remove(identity)`. Removal deletes the declaration and its approvals
  in every space. Approval is
  per exact identity and space, for a subset of the declaration. Before
  approval, the page shows that exact identity, space, and each selected read
  and write kind. Effective
  access is the intersection of the current declaration and approval for that
  operation and space. Missing entries are refused. Widening a declaration
  does not widen an approval; withdrawal applies to the next call.
  Each card offers "Approve all requested" (S394): one `owner.approve` with
  exactly the declared read and write kinds the card shows, in the loaded
  space; the per-kind boxes and "Approve selected" remain for a partial grant.
  Nothing is approved before the click.
- `subject(space, type, title, body, refs) -> id`, `get(id)`; `state(space,
  subject, kind, value, basis, prov, voice)`, `draft(space, subject, kind,
  value, basis, prov, voice)`, `retract(space, subject,
  kind, voice)`; `current(space, kinds, subjects?) -> list<attitude>`;
  `drafts(space)`; `claim(space, worklist, item, ttl)`, `claims(space)`;
  `history(space, kinds, subjects?)`; `relay-role(space, name, item, value,
  request)` (section 5).
  Subject types and worklist names use canonical kind IDs too. `get(id)` resolves
  its stored space and kind before checking access. `current` and `drafts`
  omit entries whose subject's stored space or kind the caller may not read.
  Drafts and claims expose only entries whose stored space and kind the caller
  may read. Every reference and batch item is checked against its stored
  space and kind.
- `history(space, kinds, subjects?) -> list<history-entry>` reads every log
  entry of the caller's own kinds (a kind whose owner is another identity is
  refused, `kind_not_owned`; the attitudes page reads any kind), oldest first,
  with the read checks and omissions of `current`. Each entry carries a
  status: `current`, `superseded` (a newer stated entry of the same author,
  voice, subject and kind follows), `retracted` (a retraction follows),
  `retraction` (the retraction itself, with an empty value and basis), `pending`, `confirmed` or `declined`
  (a draft; a confirmed draft's stated copy follows with source
  `agent-assisted:<draft id>`). Statuses are derived from the stored log, which
  this call did not change (S273: no migration).
- `api.replay(space, name, item, value)` is the capability's cassette path.
  It requires the authenticated caller's item origin, an enabled role declared
  by that caller, its own declared kinds, and approved reads and writes in the
  space. The space must hold no live attitude. The result is a role attitude
  with `recorded` provenance; no session opens. `owner.demo-space`,
  `owner.replay`, `owner.enable-role`, and `owner.retract(space, id)` remain page-only owner calls.
  `owner.retract` returns `owner_only` for other callers and `attitude_missing` for an id that is foreign, absent, or no longer current.
  Makers handle `live_attitudes_present`, `item_not_owned`, `subject_missing`,
  `role_missing`, `role_disabled`, `not_declared`, `not_granted`,
  `caller_not_mod`, and `value_too_large` as errors.
- `basis` is stored as `opinion` or `assessment` and returned by `current`
  and `drafts`. A person's attitude defaults to `opinion` only when the page
  states it; capability and agent calls specify a basis explicitly.
- Attitudes derives voice from the authenticated host caller identity and
  rejects a mismatched voice argument. Only the attitudes page may state or
  retract as `self` (the host caller identity names only the immediate caller, so a
  call from another mod cannot show that the participant made it), except
  `sharing.share`, whose statements the person signs in the app (Q6, 8.6). A direct mod call uses `agent:<full mod identity>`;
  a declared role uses `agent:<identity>/<role>/<profile>`. MCP agents reach a capability through its tools; C1 sees the
  capability's authenticated mod identity. The capability may state in its
  mod voice or draft for the participant, whose confirmation happens on the page.
- The participant calls `owner.confirm(space, decisions)` from the attitudes
  page. Capability callers cannot confirm, approve, withdraw, remove or list
  grants.
- Event `changed()` carries no space or kind: watane sends the same event values
  to every subscriber. Subscribers re-read through checked calls.
- Shared spaces add the interface `sharing` and six owner calls (C10,
  section 8.6); on a shared space `current`, `get` and `history` read the
  members' held batches (8.5).

An MCP agent reaches a capability through its own MCP toolset. The capability
mod calls C1 with its authenticated host caller identity; it cannot substitute
the MCP caller for the host caller or state as the participant. The capability
mod may submit a draft for participant confirmation. An MCP agent identity
cannot declare C1 kinds or receive C1 grants directly.

A maker imports C1's `api` and `changes` interfaces. Its capability mod calls
`draft` with its own `agent:<identity>` voice. On the attitudes page, the
participant's confirmation creates a stated `self` attitude, keeps the draft's
capability and space, and sets `prov.source` to `agent-assisted:<draft id>`.
The maker does not import `mods:attitudes/owner`; that
interface is for the attitudes page and requires a separate grant.

R3.2 accepted risk: a participant can still confirm a draft after its capability's grant is withdrawn or its declaration
is removed; `prov.capability` preserves its origin.

An approval is authority for the immediate caller. In a chain such as triage
calling rating, attitudes sees rating; rating polices its own callers.

Not protected: F-AGG-4 is not enforced by the aggregate crate. A basic capability defines its aggregates over its own kinds; a higher-level capability may compose others under C1 declaration and per-space approval.
Not protected: C1 provenance cannot distinguish two MCP agents acting through the same capability; that capability polices and may record its own callers in source provenance.
Not protected: R1.3 accepted risk: the global sequence counter exposes activity across spaces through gaps in identifiers and sequence numbers.
Not protected: R2.1 accepted risk: callers can distinguish an existing unreadable subject id from a missing id by access errors, and readable subjects can expose unreadable refs; no content is returned.

Run `python3 tests/conformance.py` from this repository to check the real
attitudes provider with its fixture consumer in a Watane preview. This suite
checks the provider contract for that identity; other consumers declare and
test their own kinds and grants.

`state` and `draft` take a `basis`. Each capability's own interface is
offered three ways: to its page, to other mods by watane's mod-to-mod
calls, and to agents as a toolset over MCP (`spec/TECHNICAL.md`, agent to
host, `/mcp/<toolset>`), within the consent the participant gave
(F-AGT-5).

## 8. Sharing (stage 5)

A shared space is a space whose authors are its members, each on their own
watane home. Each member's attitudes in it travel as one signed batch per
share; every home that holds the same batches computes the same aggregates.
This section covers ST5: about three members, one convener, invites and
joins. Leaves, removals, re-invites, lenses over remote authors and agent
voices in a shared space (Q2) come later. The design record
is `design/sharing/DESIGN.md`.
Realises: F-SHR-1, F-SHR-2, F-SHR-3, F-SHR-4, F-SHR-5, F-SHR-6, F-SHR-7, F-SHR-8, F-SHR-9, F-SHR-10, F-AGT-6, F-SAF-3.

### 8.1 Space, convener, members

- **Space id.** `shared:<convener key>.<nonce>`: the convener's public key
  (52 characters of z-base-32, watane `log` 4.1) and 32 lowercase hex
  characters that the page draws with `crypto.getRandomValues`. The id is
  the space's local name on every member's home. C1 refuses a call naming a
  `shared:` space that this home did not create or join (`not_shared`).
- **Convener.** The member whose key the id names. Only the convener's
  batch carries a roster: the space's title and the keys it invites. The
  convener invites with `owner.create-shared` (the first batch) and adds
  keys later with `owner.invite` (a new batch); each is one confirmation.
- **Invite.** The space id as text, handed over outside watane. A member
  joins with `owner.join(invite)`: this signs nothing; it records the space
  as joining, and the space is joined once a convener batch that names the
  member's own key is accepted (8.4). A home that is not in the roster shows
  `not_invited`.
- **Members.** The convener plus the union of every roster in the
  convener's accepted batches, at most 16 keys. A key once invited stays
  invited (removals come later). A key's location comes only from
  `watane:host/followed-keys@0.2.0` for that key: a member must follow the
  others in watane to fetch them.
- **Own key and asker.** At create and join attitudes reads
  `identity-sign.own-public-key()` and stores it with the space. The asker
  of the convener's first accepted batch is the space's asker; every batch
  of the space must carry it.

### 8.2 The batch

A batch is the whole of one member's current stated attitudes in the space,
not a delta: the newest batch of an author replaces every earlier one, so a
reader that missed a batch loses nothing. A member's log in a space is the
sequence of its batches, numbered by `seq` from 1. The payload is the bytes
that the member signs:

```
payload   = %x01 space author seq roster subjects attitudes
space     = str            ; the space id
author    = str            ; the signer's key, 52 z-base-32 characters
seq       = u64            ; 1, 2, ... per author and space
roster    = %x00 / %x01 str u16 *str   ; none, or title, count, keys
subjects  = u16 *subject   ; ascending by id bytes, unique
subject   = str str str str u16 *str str
            ; id, kind, title, body, count, refs, capability
attitudes = u16 *attitude  ; ascending by (voice, subject, kind) bytes, unique
attitude  = str str str bytes u8 str str
            ; voice, subject, kind, value, basis (0 opinion, 1 assessment),
            ; capability, source
str       = u16 length, UTF-8 bytes; no Cc or Cf characters
bytes     = u16 length, bytes
```

Integers are big-endian. The form carries no clock: order is `seq` alone,
and two homes encode the same state to the same bytes. Limits: payload at
most 65,536 bytes (P17), value at most 4 KiB, title 1 KiB, body 8 KiB, the
field limits of sections 2 and 3, roster keys ascending, unique, never the
convener. A decoder refuses anything else: another version byte, trailing
bytes, order, duplicates, a basis above 1, a roster in a non-convener batch
or none in the convener's. Every subject and attitude kind is a canonical
kind (section 2: `<identity>#<capability>.<name>`, no `:`); the encoder
refuses any other (`form`). In a shared space `api.subject`, `api.state`
and the changes of `sharing.share` refuse one (`invalid_type`,
`invalid_kind`) for every caller, the page too, so no home stages a batch
that readers refuse (S420).

- **Subjects travel with their maker.** In a shared space C1 mints a
  subject id as `<kind>:<own key>.<n>`. A batch carries every subject that
  its author made in the space, and only those: each id's key part starts
  with `<author>.`. A member who joins later reads the scale and its entries
  from their makers' batches.
- **Only the participant's own voice travels** (Q2 stays open). Every
  attitude of a batch has voice `self`; a decoder refuses any other voice
  (`form`). In a shared space C1 refuses `state` in an agent voice, direct
  or by role (`agent_voice_not_shared`); an agent drafts there instead
  (F-AGT-2). Drafts never travel; a confirmed draft travels as the `self`
  attitude it became, with its `agent-assisted:` source. The form keeps the
  `voice` field, so a later answer to Q2 needs a new version byte only if
  it changes what a reader accepts.
- **Signature.** The member's home asks
  `watane:host/identity-sign@0.2.0` `sign(purpose, bytes)` with purpose
  `attitudes/space-batch/1` and the payload. watane signs
  `watane/mod-sign/1\0 || u16 asker || u16 purpose || u32 payload` (log 4.4)
  after the person's yes in the app, and returns `signed { asker, signature }`.
- **File.** `attitudes-batch/1` and `0A`, then u16 asker length, asker,
  the 64 signature bytes, u32 payload length, payload; nothing after it.

### 8.3 Share and publish

`sharing.share(space, changes)` (8.6) builds the next batch in memory,
from the caller's **share scope**: the kinds it may write in the space (its
approved writes; every kind for the attitudes page). The new batch holds,
for each kind in the scope, the local current `self` attitudes and the
subjects this member made, with `changes` applied as `self` statements;
for each kind outside the scope, exactly the attitudes and subjects of the
member's newest batch (none before the first). The roster is the newest
batch's, except that a convener removes members marked compromised in its
current followed keys before signing. `owner.create-shared` and `owner.invite`
also add members. `seq` is
one above the member's newest batch. A capability therefore never sends
another kind's pending change, and its share never drops another kind's
shared attitudes.

Staging: until the signature is back and verified, `share` writes nothing.
It encodes the payload, checks the 65,536-byte limit (`batch_too_large`),
asks `identity-sign.sign`, and verifies the result as a reader would (8.4)
against its own key. Only then does it commit, in one state write: the
changes appended to the local log as `self` statements, and the batch
stored as the member's newest. A refusal, a missing identity, an oversized
batch or a failed check returns its error before that write, so the local
log, the pending changes and the held batches are byte for byte as before.
`create-shared` and `invite` stage the same way. Each signing call
reloads committed state after the signature. It merges a claim and its turn
sequence into the signed state, and commits the batch and state together
before publishing. A concurrent change to another field refuses the stale
signature with `state_conflict`; a conflict during the final commit
returns `state_conflict` without publishing. The signed payload and signature
were made for the earlier state, so this path does not retry them after a
conflict; a new attempt must ask the participant to sign the new batch.
For `create-shared`, `invite`, and a convener's `share`, every member retained
in the signed roster is checked again against the current followed keys after
the signature and state reload.
An unfollowed or compromised proposed member returns `state_conflict`
before either state or batch bytes are staged.
Known verification limit S511 A1.4: a claim committed during a pending
signature has not been tested on the real host; `serve` has no signer and
contract fakes sign immediately. `tests/sharing_sign_claim.py` waits for a
controllable signing provider.
Known limit S514 A1.1: a follow can change between the post-signing recheck and
the final state commit or publication; that short synchronous window remains.
Verification limit S514 F1.1: unit tests reach the signed reload seam and a
source scan pins the proposed-member argument at both host call sites; no
real-host test changes followed keys during a pending signature.
Before signing, an unfollowed proposed member returns `member_not_followed`
and a compromised one returns `compromised`. After signing, either change
returns `state_conflict` before state or batch bytes are staged.
After the commit, attitudes writes the file through
`watane:host/picked-folder@0.2.0` `write` at `attitudes/<convener key>.<nonce>.batch`. A failed file write
still keeps the signed batch (`written: false`); `owner.publish` writes it
again without asking; it is the page's alone, because the file carries
every kind of the batch. The person copies the folder's `attitudes/` beside their published
channel, so that its URL is the member's followed location followed by
`attitudes/<convener key>.<nonce>.batch`. Publishing to a host is the
person's own step: no watane grant uploads it.
For a convener, `owner.publish` refuses to write an old signed batch whose
roster still names a now compromised followed key. The convener shares again
to sign a new roster before writing its file.

Local writes in a shared space (`state` and `retract` in the `self`
voice, `draft`, owner confirmation) change the local log as in a local
space; they are pending until a share whose scope holds their kind.
`sharing.pending(space, kinds)` lists, for the given kinds, the local
current `self` attitudes that differ from the member's newest batch; every
kind must be an approved read of the caller (`not_granted`), as for
`api.current`.

### 8.4 Fetch and check

`sharing.refresh(space)` reads `followed-keys.list()` once and, for each
member other than this home that is not excluded, followed, not
`compromised` and has a `location` (else `not_followed`, `compromised` or
`no_location`, with no request), asks watane's
`watane:host/followed-read@0.2.0` `get(<member key>,
"attitudes/<convener key>.<nonce>.batch")` (S406). watane, not attitudes,
joins that path beneath the HTTPS base the person explicitly followed for
the key, and refuses a key that is not so followed (`not_eligible`), a
local address, a redirect and a body above 4 MiB (watane host 6.14). The
call returns when every member's answer is checked; nothing is left
`fetching`. Status 200 with at most 66,000 bytes is a candidate; 404 and
410 are `not_found`; any other status, `invalid-path`, `timeout` and
`failed` are `unreachable`; `too-large` or a longer body is `too_large`;
`no-app` and `unavailable` are `unavailable`; `invalid-base` is
`invalid_location`. Each candidate is checked against the followed trust
snapshot of that `refresh` call. Without the `followed-read` grant, or
after the person withdrew it, watane fails the whole `refresh` call with
`not_granted` before any request (its W9 stub): nothing is stored, and the
page shows the members as they were with that reason (8.5). `owner.join`
fetches nothing; the page refreshes after it. `owner.offer(space, bytes)` hands a file in by hand and passes the
same checks from step 1. Each candidate, in this order:

1. The envelope parses strictly (`form`); the asker equals the space's
   asker (`asker_mismatch`).
2. The payload decodes strictly (8.2, `form`).
3. Its `space` is this space (`foreign_space`).
4. Its `author` is the key the file was fetched for (`wrong_author`), or,
   offered, a member (`not_member`). This home's own key, from
   `own-public-key`, is accepted only by offer.
5. Any other author is a key in this call's `followed-keys.list()`
   (`not_followed`), not marked `compromised` there (`compromised`); its
   key for step 6 is that followed key. A member someone unfollowed is
   refused here, fetched or offered, and its held batch stays as it was.
   A compromised author is refused before signature verification, so even an unsigned offered file naming that already compromised author returns `compromised`; the exclusion comes from the followed-key flag, not from the offered file. (#176)
6. The signature verifies, strictly, over the log 4.4 message built from
   the envelope's asker, the purpose `attitudes/space-batch/1` and the
   payload, under the author's key (`bad_signature`). Attitudes verifies in
   its own logic (Q6, Q7).
7. A convener batch's roster keeps every key of earlier rosters except keys
   this home marks compromised in its followed keys (`roster_shrunk` otherwise);
   a non-convener author is a member (`not_member`); its
   subjects are its own (`form`).
8. Order: `seq` above the held one is accepted; equal with equal bytes is
   `unchanged`; below is `stale`; equal with other bytes is `equivocation`.

An accepted batch replaces the author's held one, its bytes in their own
state key `attitudes-v2-batch:<encoded space>:<author>` (raw bytes, not in
the v1 JSON), with `seen`, the home's clock when first accepted. Each
outcome is kept as the member's last check. Any accepted batch emits
`changed`. An equivocation or a compromised flag excludes the author until
the person removes the space; the reasons stay visible. Removal is after ST5.
Offer and refresh commit these writes through the bounded C1 conflict retry,
including their last-check updates. A repeated conflict returns
`state_unavailable`; the signed path in 8.3 does not retry.
If one member's ingest exhausts its retries during refresh, refresh still
commits the other members' check reasons, then returns `state_unavailable`.
The failed member receives no new check reason.
Known limit S526 A1.1: an offer or refresh uses its call's followed-key
snapshot through all retry attempts. A follow change between that snapshot
and a later attempt can leave a newly untrusted batch accepted; a conflict
from another state writer must also occur. This is the S514 A1.1 class.
Known limit S526 A1.2: if `followed-keys.list` repeats a key, author,
proposed-member, signer roster filter and roster-removal checks use its first entry. The provider's
duplicate-key behavior is not specified here.
Known limit S526 A2.1: refresh's per-member ingest retry does not recheck the
caller's read grant. The final refresh write rechecks it, and no batch reaches
the caller during ingest.

### 8.5 Reads

Not protected A1.1 (#176): if this home's own key leaves the roster or becomes excluded, `api.get` no longer reads its own shared subjects by id. This follows the current-roster rule below.

- `api.current(space, kinds, subjects?)` on a shared space returns the
  attitudes of every counted member's held batch, its own included, and
  nothing pending: `author` is the member's key, `state` is `stated`, `seq`
  the batch's, `id` `<author>/<seq>/<index>`, `prov` the batch's capability
  and source with this space, sorted by author, voice, subject and kind. The
  read checks of section 7 apply, per kind. Two homes that hold the same
  accepted batch bytes for every author and exclude the same authors return
  the same list (F-AGG-1); `sharing.members` names each author's `seq`, and
  two batches with one `seq` but other bytes are S7.
- `api.get(id)` resolves a shared subject from the held batch of its maker
  only while that maker is in the current roster and not excluded; otherwise
  it reads as `none`.
- `api.history` on a shared space returns the held batches' entries, each
  `current`: older batches are not kept.
- **Member states.** `shared`: a held batch, confirmed by the last check.
  `silent`: a held batch, still counted, which the last check did not
  confirm; its reason names why. `missing`: no batch held yet. `excluded`:
  equivocation or a compromised key; not counted. Reasons: `not_followed`,
  `no_location`, `not_eligible` (followed, but not by an explicit follow),
  `invalid_location`, `unavailable`, `not_found` (404 or 410),
  `unreachable`, `too_large`, and the check codes of 8.4. When watane
  refuses `refresh` with `not_granted`, the page shows every other member
  with that reason for the moment, `missing` or `silent` as above; it is
  not stored.

### 8.6 The interface (C10)

C10 extends C1: one interface `sharing` in `mods:attitudes@0.2.0`,
exported by the world `attitudes` beside `api` and `owner`, and six owner
calls. C1-async keeps their meaning and errors while making each callable function async.

```wit
interface sharing {
  use api.{attitude};
  enum member-state { shared, silent, missing, excluded }
  record member {
    key: string,
    convener: bool,
    this-home: bool,
    state: member-state,
    seq: option<u64>,
    seen: option<u64>,
    reason: option<string>,
  }
  record space-info {
    space: string,
    title: string,
    convener: string,
    asker: option<string>,
    joined: bool,
    members: list<member>,
  }
  record share-statement {
    subject: string,
    kind: string,
    value: list<u8>,
    basis: string,
    source: string,
  }
  record share-target {
    subject: string,
    kind: string,
  }
  variant share-change {
    state(share-statement),
    retract(share-target),
  }
  record shared-batch {
    seq: u64,
    bytes: u32,
    written: bool,
  }
  spaces: async func() -> result<list<string>, string>;
  members: async func(space: string) -> result<space-info, string>;
  refresh: async func(space: string) -> result<space-info, string>;
  pending: async func(space: string, kinds: list<string>) -> result<list<attitude>, string>;
  share: async func(space: string, changes: list<share-change>) -> result<shared-batch, string>;
}
```

```wit
// added to world attitudes
export sharing;
```

Grants, per kind (F-SAF-1). A capability calls `spaces`, `members` and
`refresh` with an approved read of some kind in the space (`spaces` lists
only those); these return keys, states and `seq`, never an attitude.
`pending` returns only the kinds asked, each an approved read. `share`
needs an approved write of every kind in `changes`, and sends only its
share scope (8.3). The page calls all of them, with every kind. `share`
stamps each change `self`, with the caller's identity as capability: the
person's yes in the app is the source guarantee (Q6).

```wit
// added to interface owner
use sharing.{shared-batch};
record followed-key { key: string, location: option<string>, compromised: bool }
followed: async func() -> result<list<followed-key>, string>;
create-shared: async func(title: string, nonce: string, members: list<string>) -> result<string, string>;
invite: async func(space: string, members: list<string>) -> result<shared-batch, string>;
join: async func(invite: string) -> result<string, string>;
offer: async func(space: string, bytes: list<u8>) -> result<string, string>;
publish: async func(space: string) -> result<shared-batch, string>;
```

`create-shared` and `invite` sign one convener batch each. `offer` returns
the check's outcome (`accepted`, `unchanged`, or a code of 8.4 as `err`).
Errors of the new calls: `not_shared`, `not_member`, `not_invited`,
`not_convener`, `space_exists`, `invite_invalid`, `nonce_invalid`,
`too_many_members`, `member_not_followed`, `batch_too_large`, `refused`,
`no_identity`, `own_head_unconfirmed`, `compromised`, `sign_unavailable`,
`sign_invalid`, `nothing_signed`, `not_granted`,
`agent_voice_not_shared`, and the codes of 8.4.
`changes.changed()` fires when a share or a check stores a batch.

### 8.7 What sharing uses from watane

The V7 asks of stage 5 are met by P16 and P17; no W4 (mod-defined kinds on
the data plane) is needed, and watane carries no attitude (Q3).

| Need | watane interface | State |
|---|---|---|
| sign a batch after the person's yes | `watane:host/identity-sign@0.2.0`: `own-public-key`, `sign(purpose, bytes) -> signed { asker, signature }`; message `watane/mod-sign/1` (log 4.4) | on watane main (`55bf3c42`, P17) |
| write the batch file | `watane:host/picked-folder@0.2.0`: `write`, `read`, `%list` in one folder watane makes for the mod (host 6.12 of `spec/design/grants/folder/SPEC.diff`) | released in watane 0.1.4 (S391) |
| keys and locations of members | `watane:host/followed-keys@0.2.0`: `%list() -> list<followed-key { key, location, compromised }>` | on watane main (P16) |
| fetch a member's file | `watane:host/followed-read@0.2.0`: `get(key, path) -> result<response { status, body }, error>`, a bounded GET beneath the base the person explicitly followed for `key`; the grant `followed-read` derives from the import, no `[http] hosts` (host 6.14, P21) | released in watane v0.1.5-rc.1 (S400); attitudes pins v0.1.5-rc.9 for host 0.2.0 (S493) |
| verify Ed25519 in the logic part | `ed25519-compact`, default features off (Q7) | `=2.6.1` in watane-dev 0.1.4's allowlist (S398) |

The host interprets no batch and verifies nothing: attitudes does. The
gate, CI and `wit/deps/watane-host/host.wit` use exactly watane
v0.1.5-rc.1 (`check.sh` refuses another `watane-dev`).

### 8.8 Previews and contract tests

A preview has no identity: `share`, `create-shared` and `invite` return
`no_identity` there, and the page says sharing needs the watane app with
the person's identity: a preview, or a home without the app, cannot share
(S420, #119). Contract tests use watane's fakes by their interface names:
`watane:host/identity-sign` with `own-public-key` as RFC 8032 test 1's key
and `sign` as a fixed signature over the golden payload (explicit test
data), `watane:host/followed-keys` with fixture keys and locations, and
the disposable folder that Harness gives `watane:host/picked-folder`.
Fetch runs in contract tests on watane-dev's fake of
`watane:host/followed-read` `get` (one fixed answer per test file; absent,
`not-eligible`): `tests/sharing_fetch_*.json` hand the golden files to
`refresh` and assert the outcome, the reason or the held batch.
`owner.offer` takes the golden files through the same checks. A preview
cannot fetch: it has no identity, so it cannot join a space (watane dev
P17), and its `--followed-read` fixture answers without a socket. The golden files, and
the generator that makes them with an Ed25519 implementation independent of
the logic's, live in `tests/fixtures/sharing/`; `design/sharing/DESIGN.md`
lists them.

## 9. Open questions

- **Q1 Engine language.** Proposed: the crate is Rust (watane mods are Rust
  in wasm), and `../computenet-next`'s Python model stays the reference
  spec it is checked against. This shapes computenet-next; the human
  decides.
- **Q2 Agent voices when shared.** Inside the participant's confirmed batch
  (stage 5 default), or a delegated key that publishes without asking.
  The second weakens a security check: the human decides.
- **Q3 Where the log lives when shared (decided for ST5, S396).** Beside
  the channel: each member's batch is a file at their followed location
  (8.3), never in the channel; watane carries no attitude and needs no W4.
- **Q4 Public until private (decided for ST5, S396).** A shared space is
  public: anyone who knows a member's location and the space id reads the
  member's batch. The page says so before the first share (F-SAF-3).
  Private spaces wait for watane's private channels.
- **Q6 Who guarantees a statement's source (decided 2026-12-01, the
  human; checking is the mod's, 2026-12-04).** The guarantee comes from
  where the participant interacts: the watane app, which asks the person
  before each P17 signature (watane `identity-sign`, log 4.4). The host
  signs and verifies nothing for a mod: the mod that relies on a signature
  checks it, in its own code. Attitudes asks for the person's signature on
  each shared batch and verifies every batch it reads (8.4). Until a
  signature reaches a local statement, the rule of section 7 holds and
  other mods draft.
- **Q5 One store or per capability.** Default one `attitudes` mod, so
  subjects travel (A2). Per-capability stores would need a cross-mod
  subject scheme instead.
- **Q7 Where the Ed25519 check runs (decided 2026-12-05, the human).**
  Attitudes verifies each batch in its logic part with `ed25519-compact`
  (pure Rust, default features off). Watane remains a thin layer between
  the OS and mods: its host signs on request after confirmation, while the
  mod checks the result and all remote batches. Watane-dev 0.1.4 adds the
  crate to its allowlist; the verifier's unit tests use RFC 8032 vectors.
- **Q8 Which hosts a home fetches from (decided 2026-12-05, the deputy;
  S406).** Each automatic fetch reads beneath the base the person
  explicitly followed for that member, through watane's `followed-read`
  grant (P21, watane v0.1.5-rc.1), as in 8.4. The fixed `[http] hosts`
  list is gone. A member that watane does not make eligible (a derived or
  invitation-only follow) is handed in by file through `owner.offer`.

## 10. Security boundaries

Not protected: after a downgrade then re-upgrade, grants withdrawn under the old version count again from stale v2 keys until the next write.
Not protected: an owner who deliberately crafts two long space names or subject ids whose digests collide can make their own home unwritable (`state_key_collision` on every save).

Not protected R4.1: the owner may deliberately mark a space containing live
attitudes as a demo. Its recorded and live attitudes then enter the same
aggregates; the replay remains labelled `recorded`.
Not protected R4.2: an owner-picked cassette can name another capability's role;
the owner can replay it in a space they marked demo, using a file they chose.
Capability replay is confined to its own created item and enabled role in a
space without live attitudes.
Not protected R2.4 (S384 R2.1, documented S387 as W6.4): if several enabled
roles share an item kind, the owner page's demo row claims under the first in
identity order.
Not protected A2.1: space names with outer whitespace made before S290 are
not reachable from the owner page after it trims names; Remove revokes their
approvals in every space.
Not protected R2.1 (S304): linked names with other default-ignorable fillers
and lookalikes, including U+3164, U+FFA0, U+115F, U+2800, U+034F, U+FE0F,
inner U+2028 and homoglyphs, can open a different space that looks similar.
Not protected R2.3 (S329 accepted): linked `subject` and `kind` are not screened
for control or format (Cc/Cf) characters; the link values are only compared,
never displayed.
Not protected R3.1 (S329 accepted): if a capability writes while the owner
retracts, the refresh can steer focus to another row; no attitude is changed
without the owner's separate click or key press.
Not protected (S340 accepted, as R3.1): after an outside replacement, focus moves to the replacement's Retract without the key guard; a key press repeated at once can retract it.
Not protected R2.2 (S329): a crafted link can show the fixed missing-target note
or highlight a current attitude beside Retract. Nothing is retracted without the owner's click.
Not protected A2.2: a capability could make `api.roles` fail and hide enabled
roles on the owner page. The page reports the failure and keeps draft and access
actions available; Withdraw and Remove still clear role enablement.
Not covered: a host call that never returns leaves every owner action disabled
until the page is reloaded.
Not covered A3.1 (S304): a refresh response that arrives after a newer one can show stale
drafts until the next change or Load. Nothing is lost or wrongly stored, and owner
actions stay gated by the loaded space.
Not covered A3.2 (S308): if a linked space's `history` call throws after its drafts load,
the page treats the link as unloadable: it notes that the space could not be opened and shows
`default`. Nothing is stored; loading the space by name opens it.
Not protected: inside-view ids are truncated; ids with a long shared prefix can look alike;
the full id is in the node title (S315 R1.1).
Not protected R4.3: owner-replayed `recorded` attitudes of any identity do not
close the capability replay gate; they are not live under section 6.
Not protected R4.4: an owner retraction in a demo space counts as live, so
one-click capability replay is refused until the demo is reloaded. A granted
capability can also infer whether other capabilities' kinds have live attitudes
in its approved space from `live_attitudes_present`.
Not protected R3.1 (S273): attitudes does not verify the provider of a verdict
relayed through `relay-role`, nor its request id. The relaying capability
answers for both; the voice is in that capability's own namespace
(`agent:<identity>/<role>/<profile>`), its role is one the participant enabled
in the space, and it can never be `self`.

- **Caller grants (F-SAF-1).** `logic/src/access.rs`, `logic/src/history.rs`, `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, `ui-src/src/App.tsx`, and `ui/` hold the declaration, approval, read and write restrictions. A change to these files must retain per identity and per space enforcement.
  Known limit S533 A2.1: a caller who can read a worklist learns whether its active claim belongs to a live role turn.
- **Demo replay gate (F-SHW-1).** `logic/src/lib.rs`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, and `tests/fixtures/consumer/` hold the capability's own-item, own-role, enabled-role, no-live-attitude checks and the `recorded` stamp. Owner replay is a separate page-only path.
  The role and both grants are checked before C1 reads the space's log or subjects.
  Not protected R4.5: capability replay needs no demo mark; recorded attitudes remain in aggregates.
- **Offline page (F-SAF-2).** `tests/offline_s384.py`, `tests/offline_s384_test.py`, `tests/role_mock.py`, and `ui/` hold the check that the built page makes no remote request.
  The static asset scan catches known remote URL forms in the built page but is a heuristic. The real-host replay aborts every non-local HTTP request and records every non-local WebSocket connection; either fails it. A remote WebSocket does not connect at all: the host's `connect-src` refuses it, and the replay asserts that refusal itself: it passes only on a `securitypolicyviolation` event with `effectiveDirective` `connect-src` whose `blockedURI` is the socket's URL, and fails, with what happened, on a constructor exception or on no event within the wait (S394, closing S387 R1.2; S420, #110).
  Not protected R1.4 (S387 R1.1, accepted): the static scan misses other shapes of a remote URL (concatenation around `//`, a quote inside the URL, `${}` in a template literal, `https:host`, encodings such as `\x2f` or `atob`); only the replay of the paths it drives catches them.
- **Voice and confirmation (F-AGT-1, F-AGT-2, F-AGT-3).** `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, `ui-src/src/value.ts`, `ui-src/src/App.tsx`, and `ui/` hold authenticated voice attribution and owner only confirmation.
  Not protected F-AGT-1: `enable-role` binds identity and name, not the declaration shown; a redeclaration between render and click is not protected.
- **Role claim lifecycle (F-WRK-3, F-WRK-4, F-AGT-1).** `logic/src/lib.rs`, `tests/role_mock.py`, and `tests/fixtures/aggregate/` hold the claim before C5, its release after completion or observed failure, and the default dropped-import probe. A cancelled call marks its turn dead in memory; live calls ignore its claim (section 5).
- **Shared batches (F-SHR-3, F-SHR-5, F-SHR-6).** `logic/src/sharing/`, `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `mod.toml`, `wit/deps/watane-host/host.wit`, `tests/sharing*.json`, and `tests/fixtures/sharing/` hold the batch form, the share and its one confirmation, its share scope and staging (8.3), and the checks of 8.4: strict form, asker, own space, expected author, followed and not compromised, signature under the followed key, roster, and order by `seq`. A fetch asks watane's `followed-read` only for a followed, uncompromised member with a location, by that member's key and the fixed batch path; watane chooses the base (S406). A change to these files must keep every check, in that order, before a batch is stored or read, and keep every C10 read and share within the caller's approved kinds.
  A convener's next signed roster leaves out each member whose followed key is marked compromised. A reader accepts the removal only when its own followed keys also mark that member compromised; it never counts that member's held batch after accepting the new roster.
  Not protected S1: a member's static host, or the member, can withhold newer batches; a home then counts the newest it holds and shows its `seq` and `seen`. Homes agree only when they hold identical accepted batch bytes for each author and exclude the same authors.
  Not protected S2: the app shows the asker, purpose, length and digest, not the attitudes; a granted capability can put values of the kinds it may write into the person's batch that its page did not show. The person's yes covers them; the attitudes page lists each own batch after it is signed.
  Not protected S3: a key in the roster names no person; the convener and the members check keys outside watane. An invite names its convener's key; a person who follows a different key under the same name joins that space.
  Not protected S4: a shared space is public (Q4), and a location may be private or LAN (watane AR3, AR4).
  Not protected S5: a `local/attitudes` asker names no publisher; any folder mod with that slug on a member's home can ask that member for a batch signature, with the person's yes.
  Not protected R1.1 (accepted): a capability with an approved write scope can ask for a signature on an unchanged batch through an empty share; the person can refuse the prompt. A zero-write-scope capability now receives `not_granted` before prompting.
  Not protected R1.2 (accepted): `sign_batch` verifies the returned signature but does not require the returned asker to match the space asker; a later share under another asker is refused by readers with `asker_mismatch`.
  Not protected R1.3 (accepted): a person can offer a batch signed by this home's own key before that key appears in the roster (8.4 step 7); the person must hand in their own file.
  Not protected S6: a member's own batches restart at `seq` 1 when its home loses the space's state and its folder; others then hold its older, higher batch as newer. The member offers their last file to recover.
  Not protected S7: an equivocation is found only by a home that saw both batches; homes that saw one count it.
- **Aggregate ownership (F-AGG-4).** `logic/src/access.rs` and `wit/attitudes.wit` hold C1 declaration and per-space approval; `attitudes-agg/`, `scripts/copy-agg.py`, and `tests/fixtures/aggregate/logic/src/attitudes_agg/` hold deterministic evaluation and copy integrity. A capability may use only its approved C1 reads.
