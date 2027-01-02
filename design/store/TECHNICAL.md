# attitudes store: technical specification

How the store realises its FUNCTIONAL: subjects, attitudes, roles and claims, the pages and the C1
interface. It holds sections 2, 3, 5, 6 and 7 of attitudes.

## 2. Subjects

Realises: F-SUB-1, F-SUB-2, F-SUB-3

| Field | Meaning |
|---|---|
| `id` | `<type>:<key>`; the key is a content hash where two authors must meet on one subject (a claim's canonical text), else random |
| `type` | owned by one capability: `item`, `rating.dimension`, `deliberation.claim`, `deliberation.edge`, … |
| `title`, `body` | text, at most 1 KiB and 8 KiB |
| `refs` | other subject ids, ordered (an edge's source and target, a comparison's pair) |
| `origin` | the capability and space that made it |

A subject is immutable. A changed title is a new attitude of kind
`subject.title` by its author, so wording disagreements stay visible.

The store uses host state keys. `attitudes-v2-subject:<encoded id>` holds one immutable subject; `attitudes-v2-space:<encoded space>` holds that space's subjects, logs and claims; `attitudes-v2-access` holds declarations, roles, the sequence counter and an identity list; `attitudes-v2-meta:<encoded space>` holds that space's role enablement, demo flag and shared-space metadata; `attitudes-v2-grants:<encoded identity>` holds one identity's approvals across spaces; `attitudes-v2-index` holds space and metadata key lists, per-space revisions and a marker epoch drawn from host randomness. Short names use `h:` plus hex UTF-8 bytes; long names use `d:` plus a fixed-size digest and prefix, so the two forms cannot alias and every subject, space, metadata or grant key, including its tag, is at most 1024 bytes. A write refuses duplicate keys, and a subject read verifies the stored id matches the requested id. An authorized local call fetches its subject or space key and the shared access, its own metadata and caller grant keys. C1-SP fetches those access and grant keys plus the revision index. `declare` fetches and writes the shared access and caller grant keys without space shards. Owner grant listing and other global operations may read all grants and space shards. Existing `attitudes-v1` homes remain readable until their first write creates the v2 keys. Homes from the earlier v2 layout, with all approvals in `attitudes-v2-access`, remain readable; their first write migrates approvals and per-space metadata to their respective keys in one host transaction. The index is staged before the new access key, and a new access key paired with an old index, or the reverse, is refused as `corrupt_store`; a refused or conflicted migration leaves the old layout authoritative. Removing an identity or its last role setting stages an empty value for the retired key so a later declaration, approval or local write cannot revive it. Both migrations preserve every existing C1 answer, including ids and log order. After migration, v2 is the write source and v1 is an untouched backup.

Known limit A3.1: an S282-era home with v1 and v2 access but no v2 index is refused by capability reads and local writes; an owner write or changed declaration can heal it.

Known limit: a space read (`current`, `history`, `drafts`, `claims`) costs the whole space; per-subject log shards are not designed yet. Local `get` and `current` read the revision index to refuse a mixed layout; the index grows by about 14 bytes per space. Local writes and C1-SP also read it. A caller reads only its own grant key, which grows by about 112 bytes for each space where that caller is approved. Reads do not pay for attitude data or grants of other identities. A one-subject `get` reads only its subject shard in v2 homes; the first read in a v1 home still scans the v1 store.

R1.2 accepted risk: the first migration write still reads the whole v1 JSON value, limited to 4 MiB; JSON number arrays expand byte values about 3–4 times. Global operations may still read and rewrite every v2 shard. Subsequent local subject, attitude and claim writes stage only access metadata, the index, the affected space and metadata shards and its subject keys, so their work grows with that space, the index and shared metadata. The retained v1 backup increases stored bytes until removed by a later migration policy.

## 3. Attitudes

Realises: F-ATT-1, F-ATT-2, F-ATT-3, F-ATT-5, F-AGT-1, F-AGT-6, F-AGT-7

| Field | Meaning |
|---|---|
| `author` | participant key behind the attitude: `self` in a local space; the member's public key in a shared space (8.5) |
| `voice` | `self` for a page statement or an expressly allowed direct mod statement, `agent:<full capability mod identity>` for a direct capability call, `agent:<caller identity>/for:<named mod identity>` when that caller names another mod, `agent:<identity>/<role>/<profile>` for a role, or `agent:<identity>/<role>/<profile>/judge/<label>` for a labelled relay (section 5); external agents call the capability's interface |
| `subject` | a subject id |
| `kind` | canonical `<full caller identity>#<capability>.<name>`; the latter part is its presentation. The full identity owns a kind it declares for writing, so two publishers with the same slug keep distinct kinds |
| `value` | CBOR, at most 4 KiB, validated by the kind's capability; numbers are integers (per-mille, milli-points) so every home computes the same |
| `basis` | `opinion` or `assessment` (F-ATT-5) |
| `prov` | authenticated caller identity and actual space stamped by attitudes; caller-supplied source refs (subject ids, transcript lines, another capability's aggregate an app read) only explain the attitude and confer no authority |
| `seq` | the position in the author's own log |
| `state` | `stated`, or `draft` (an agent's proposal in its participant's name) |

The subject origin is stamped with the authenticated caller identity and actual space. A caller-supplied origin or provenance identity never authorizes a call.

A voice is parsed by segments: `<identity>` has exactly one `/` (`<publisher-or-local>/<mod>`), `<role>` and `<profile>` are declared slugs (1–64 bytes, ASCII alphanumeric first, then ASCII alphanumeric, `_`, `-` or `.`), and `<label>` uses the judge-label grammar in section 5. Thus a role is the segment after the identity's two segments, even when a judge label follows.

Current attitude = the newest `stated` per (author, voice, subject, kind). A labelled relay has its own voice, so statements by separate judges on one subject and kind remain current independently; a lens may weigh or exclude (weight 0) each voice independently.
Direct agent statements for two named mods likewise have separate voices. A direct self statement uses the same `self` voice as the page: the newest replaces the earlier one. The log also stores `named_mod` separately; C1 `api.attributions(space, ids)` returns each readable log entry's id, authenticated `prov.capability` as `stated-by`, and its optional unchecked `named-mod`. A page confirmation of a draft reports `page` as `stated-by` and no named mod; the draft's `prov.capability` still identifies its drafting mod. Existing C1 attitude records and calls keep their shapes.
Each author's log is totally ordered, so there is no merge rule and no
conflict: disagreement between authors is the data.

## 5. Roles

Realises: F-WRK-3, F-WRK-4, F-AGT-1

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
`api.role-turn-detailed(space, name, item, ttl)`; `api.role-turn`
stays for compiled consumers, with its three-case failure type. Both calls share the same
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
`session:<id>` provenance. Once C5 returns an answer, attitudes calls C5 `delete` on its session before checking cancellation again, including when later validation or the final write fails. A failed delete does not change the stated attitude or returned id. Provenance may name a session already freed; the key result remains available to a repeated key. If C5 later reuses an id, provenance may instead name a later session. On `session-limit`, attitudes lists its owner-scoped C5 role sessions, deletes those with an `idle` turn state, leaves `running` turns untouched, and retries the role turn once. It waits up to three seconds for a dropped turn to settle when fewer than 64 other C1 turns are live. A failed list or delete can leave the cap full. `role-turn-detailed` returns that attitude id, or the
closed `role-failure-detailed` case `claim-held`, `session-limit`, `refused`,
`unavailable` or `failed`. An active claim held by another live role turn on
that item returns `claim-held` before a new claim is written or C5 is called,
provided the caller can read the claim's worklist. A person's claim, an older
role claim without a live instance marker, or a role claim whose worklist the
caller cannot read returns `refused`; the first turn and its answer are
untouched. `role-turn` maps `claim-held` to `refused` and
`session-limit` to `unavailable`, keeping its three-case WIT type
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
Not protected A2.1 (S540 r2): after dropped turns, a burst of more than 64 concurrent role turns can be refused with `session-limit` below the cap, because the over-cap turns clean up the same idle set at once and their deletes race.
Test limit S561 A1.1 (same class as S540 A2.1; S545 r1): an unsettled C5 session after a dropped turn can make a later held-cap probe conflict or hang when rerun in the same preview. The gate runs `role-cap-held` before `turn-dropped`; the cheap check for a reversed order is to assert `refused == 64`.
Not protected A2.2 (S540 r2): while running sessions keep the cap full with fewer than 64 other live C1 turns, each over-cap call polls C5 `list` without pause for up to 3 s.
Not protected A2.3 (S540 r2): cleanup deletes only `idle` sessions and assumes C5 reports a role turn `idle` only once its answer is ready; a C5 that reported `idle` between steps of one turn would let a call at the cap delete another capability's session in flight.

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

For a distinct judge, the capability calls `relay-role-labelled(space, name,
item, value, request, label)`. It applies every `relay-role` check and stores
the same basis, mode and provenance, with voice
`agent:<identity>/<role>/<profile>/judge/<label>`. The authenticated immediate
caller supplies `<identity>`; the role must be declared by that caller and
enabled in the space. The label is 1–64 ASCII bytes, starts with a letter or
digit, and thereafter contains only letters, digits, `_` or `-`. It cannot
contain a separator or control character. Labels are case-sensitive (`Jev` and
`jev` are distinct). The label is checked before role and grant checks, so an
invalid label returns `invalid_judge_label` even for a caller without the role,
without writing. The label says which judge supplied the
assessment, as claimed by the relaying capability; attitudes cannot verify the
capability's upstream caller. The unlabelled `relay-role` and its WIT signature
stay available to existing consumers and retain the original voice.

A claim excludes another role or person from that item across worklists. A
claim's TTL is 1–3,600,000 milliseconds (one hour); longer requests are
refused, and older claims beyond that horizon are inactive. The caller must
choose a TTL that covers the agent's answer time; an answer after expiry is
refused. Disabling a role
releases its claims in that space and prevents a waiting turn from stating;
a pre-redeclare turn may finish under its saved declaration only while enabled.
Withdrawal clears the capability's claims in that space; removal clears all its claims.

The claim is committed before the one awaited C5 turn, and no transcript
page is read for its answer.
Known limit R5.3: if the host clock steps backward by more than the TTL,
another role can take an item while its prior claim is still active.
Known limit R5.4: a changed re-declaration disables a role but retains its
claims. Those items can block people and other roles for up to the claim TTL
(at most one hour), unless the owner disables the role.
Known limit R5.5: capability replay ignores active claims, so it may seed an
item another role has claimed in an otherwise empty demo space; the result
remains labelled `recorded`.
The host resolves `caller.on-cancel()` but refuses state writes from that
cancelled task, so instance memory records the dead turn; the real-host `tests/role_mock.py`
drop probe runs in the default gate and checks immediate claims and retry.
Older role claims without an instance marker retain their TTL backstop.
Known limit: a host read refusal before finalization can turn a successful
turn into `failed` and leave a stale claim record until a later
claim write prunes it; its finished turn no longer blocks a taker.
Known limit: if a final commit conflicts, the host keeps its per-commit
byte count, and state exceeds about 8 MiB, a second full save may fail and
leave a stale record; its finished turn no longer blocks a taker.
Known limit R5.7: after a failed signed-batch commit, the call's staged
state could conceivably commit later over a concurrent write; no probe has
observed staged writes after that failure.
A cancelled task writes nothing: it marks its turn dead in memory. The stale record stays stored until a later claim
write prunes it. It stops blocking a taker at once when its turn is dead or
its instance is gone, and at its TTL otherwise.
A dropped turn sends no `changed` event: the cancelled task cannot call the
host, and its in-memory release is seen by a live `claims` read or claim
attempt. The page next refreshes on another change or a manual load.
The final write preflights the host's 4 MiB per-value limit. It does not
preflight the 16 MiB per-commit total, which counts keys and values; the host
can refuse a save near that limit.

## 6. Pages

Realises: F-APP-1, F-APP-2, F-APP-3, F-APP-4, F-APP-5, F-SHW-1, F-SHW-2, F-SHW-3, F-SHW-4, F-SHW-5, F-SHW-6, F-SHW-7, F-SHW-8, F-WRK-2, F-ATT-4, F-AGT-2, F-AGT-3, F-AGT-4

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
This pattern targets F-SHW-5; F-WRK-2 remains planned until a capability provides the shared worklist read. The claim and role paths realize F-WRK-3 and F-WRK-4.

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
Known limit W6.3: disabling the matching role hides a demo row even
while the person's claim is active. C1 does not identify a human claimer
separately (W6.1), so the page cannot safely restore that row as theirs.
Known limit W6.4 (section 10, R2.4): when several enabled roles match a
demo item's kind, the owner page picks the first role in identity order, which
can belong to another capability. Its worklist then receives the owner's demo
claim.
When a typed demo item's kind belongs to a listed role but no matching role is
enabled, the owner page's worklist says to enable a matching role; for
a kind no listed role has, it keeps asking for an item ID from a listed role.

Rating and ranking's copied kit pins an earlier index component.
`copy-ui-kit.py --check` accepts only that exact prior Git blob for those two
consumers, or the current source, so drift fails.
The kit's agent voice line shows the mod, role and named for-mod with publisher keys shortened; a Full voice disclosure keeps the exact voice reachable. Its table cell wraps within the available column at phone and desktop widths. Copied kits in other mods update in their next slices.

- **One kit.** A shared UI kit (tokens, components for subjects, authors
  and voices, lens switch, worklist, provenance popover, the inside view)
  lives in this repository and is copied into each capability's `ui/` at
  build, the way `wit/deps` is. A watane page calls only its own mod's
  logic and cannot embed another mod's page (watane `F-RUN-4`),
  so an app such as triage combines capabilities by rendering the kit's
  components over data it reads through their interfaces.
  The kit's parts for numbers and marks: `AggregateValue` shows a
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
  The kit switch emits `voices: "people-first"` for the named choice. On the
  attitudes page, this counts both voice types and names the choice; capability
  pages define precedence when they adopt it.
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
  with the kit and the rating, ranking and deliberation pages.
- **Look: Drift.** The kit and every page use Drift, the house style of
  watane and its mods (watane `spec/FUNCTIONAL.md` 2.12, `F-LOOK-1` to
  `F-LOOK-4`; the mod template's `ui/drift.css`). The kit's `tokens.css` holds
  Drift's tokens and its fonts, Geist for text and Space Mono for numbers
  and labels, bundled as same-origin `@font-face` with their OFL texts. The
  `--kit-*` names stay and take Drift's values in light and dark; the agent
  voice and the split colours derive from Drift and pass WCAG 2.2 AA in both
  themes, checked by a contrast test. A voice mark keeps its shape (round
  person, dashed square agent): never colour alone. Kept from Drift: 32 px
  targets, visible focus, reduced motion and transparency fallbacks, one
  primary action per view, undo over confirm. Never the app's consent look
  (solid surface, ink double ring, mono consent mark).
- **Stack.** The kit and the pages are SolidJS built with Vite, as
  ComputeNet's agora UI; each page's `ui/` holds the built bundle.
- **Demo seed.** Each capability ships a seed: subjects, a short script of
  role runs, and a recorded cassette of agent answers, so the demo also
  runs in a preview with no agent plan (watane `F-MAKE-4`).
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
  The owner page serializes refreshes: change events during a call queue one more read after its reply. Changed-event refreshes are serialized, so an earlier refresh does not replace a later review state. A background refresh preserves the note shown after an owner action and the bytes the person typed in a draft edit.
  A manual load of the same space keeps that space marked as loaded while its calls are pending. Its visible actions use the rows then shown, and draft confirmation waits for the fresh date check. Accepted R1.1: a Drop during that reload can be followed by the reload’s earlier draft read, making the resolved draft appear pending again until the next refresh. The store keeps it resolved; a second Drop reports it already handled.
  Access cards lead with consent and kinds newly requested, group those kinds by own read, own write, and other mod, and put already approved kinds in a separate short list. An approved-only card has no ask or main Approve all button. Approve all still sends the complete declared read and write lists, retaining prior approvals. Full names discloses exact identities and kinds. The page uses the host's self identity for the same-publisher label, never a mod-provided name or a link's text. A `?space=...&mod=<encoded identity>` link scrolls to the matching stored card and focuses its action; an unknown identity opens the ordinary page. A changed declaration marks its card and disables its approval controls until the person uses the note's acknowledgement button; that action approves nothing and leaves focus in the card. Cards retain their order during background refresh, with new cards appended. A new mark clears an earlier acknowledgement status. Accepted A3.1: acknowledgement is not bound to the exact declaration version shown by the note; a second declaration racing the click can be acknowledged before it is read, though approval still needs another click and sends the current visible kinds. Approval sends kinds from the acknowledged card, and the store validates them against the current declaration. The approved write kinds covered by direct self-state consent appear beside that control.
  A new draft log entry stores optional `drafted_at` in Unix milliseconds. Entries from older homes without it remain valid. The owner-only `draft-dates(space)` reads the date and whether a current self/self statement of the same subject and kind would be replaced, by immutable draft id; `api.attitude` and its existing calls retain their shapes. The page reads subject titles and uses that owner answer to warn when confirming will replace one. Until the answer arrives, or if it fails, plain Confirm is unavailable. `owner.confirm` refuses action `confirm` when the person has a current statement of their own for that subject and kind, with `self_statement_exists`; action `replace` allows it. A rejected batch stores none of its decisions. The draft's value and source, including the editable bytes, remain in a disclosure.
  The owner page keeps a local edit by draft id during refresh. It compares the
  incoming draft with the snapshot taken when editing began; if the stored draft
  changed, it flags the edit and disables confirmation until the owner loads the space again.
  `owner.confirm` receives the bytes shown in the edit box. Accepted S661 A2.1: a background refresh can change a draft button from Confirm to Replace as the person's click lands. The button then says Replace, and a stale plain Confirm is refused by the store.
  Edits belong to the space whose list is shown; loading another space discards them. Drop of a
  draft the host no longer holds (`draft_missing`) removes its card. While an owner action runs,
  its button stays focusable (`aria-disabled`) and the others are disabled; after Confirm or Drop,
  focus moves to the next draft, or to the drafts heading when none is left. A draft's header
  names the declared role parsed after the identity's two segments; for a labelled relay it also names the judge label. The voice id sits under Technical details.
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
  The owner list uses cards so Retract stays in view at narrow widths. Each card shows its subject title and id, kind, author and voice on one line, basis, state, value and provenance; its Retract names the kind, subject and voice. The kind uses a short label; where that would collide, the line adds the mod's name and short publisher key, with the exact kind under Full names. The value reads "Value (bytes)": its bytes in decimal, separated by spaces, without zero padding (the draft editor shows hex). Ids shown in full (subject ids, the selected node's heading) break only between their parts, after `:`, `/` or `#`; never inside a part, not even at a hyphen, at any width. Known limit: the owner's list shows no attitude history. The kit copy stays unchanged for consumers.
  A consumer links to `?space=<encoded-space>&subject=<encoded-subject-id>&kind=<encoded-kind>` (standard URL query encoding). After loading, the owner page scrolls to and highlights the current attitude for that subject and kind, with the whole highlight in view, and focuses its card, so its Retract is the next Tab stop. A subject and kind with several current voice rows highlights each matching row. When no current row matches, it shows the one-line note in view under the attitudes heading; after the owner retracts the linked attitude the note reads "You retracted it.". A link that names only a subject or only a kind gets a one-line note and no highlight. The existing `#drafts` link remains valid.
  Realises: F-ATT-2, F-APP-4.

## 7. The interface
Accepted S661 A1.3: a `?space=` link can name a Unicode lookalike space, and the owner header shows that name. Approval applies only to the named space; the link handling predates S661.
Accepted S661 A2.4: in a shared space, draft replacement checks the local log containing the person's statement and replacement. The page's shared list reads published batches, which may lag until publication.

Realises: F-SAF-1, F-AGT-1, F-AGT-2, F-AGT-3, F-AGT-5, F-AGT-6, F-AGT-7, F-ATT-2, F-SUB-1, F-SUB-2

`mods:attitudes@0.2.2` exports async functions from `api`, `owner` and
`sharing`; the `changes.changed` outlet is async and returns the host's
`result<_, code>`. Its event still carries no space or kind. Other C1 calls
retain their values, errors, grants and source guarantee. `run-role` and
`complete-role` are replaced by the awaited turn functions of section 5.
Host state refusal or conflict is returned as `state_unavailable` by calls
that expose string errors; `role-turn` and `role-turn-detailed` report `failed`
instead. The error is retained rather than ignored. `role-turn-detailed` has
the five failure cases in section 5; `role-turn` keeps its three,
mapping `claim-held` to `refused` and `session-limit` to `unavailable`.
Writing C1 `api` and `owner` calls, including shared-ingest `owner.offer`,
and `sharing.refresh` commit before returning their result. Signed-batch
calls and both role turn functions follow the separate rules in sections 8.3 and 5.
On a host state conflict, these ordinary writes reload
and revalidate the operation against current state up to three attempts, so
overlapping writes do not lose either update. Watane `spec/TECHNICAL.md`'s
state-commit rule drops a conflicted transaction before the retry reads again.
An exhausted retry returns `state_unavailable` through C1's result.
Known verification limit: the host this mod is tested on runs its calls one
at a time, so overlapping writes are not verified on a real host. The two-key
grant and data recheck relies on one host transaction snapshot and conflict
checks on both keys.
Known limit: a refused commit or a partially staged failed save, including a
withdrawal or migration, could later persist its staged state, the same class
as limit R5.7 in section 5.

`attitudes.wit` is the C1 interface. A capability calls `api`; the participant uses
`owner` from the attitudes page. C1-SP is the `api.changed-spaces(marker?)`
subscriber read paired with the bare `changes.changed()` event.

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
  `owner.remove(identity)`. The page also reads `owner.self-identity()` for its authenticated publisher comparison and `owner.draft-dates(space)` for optional draft dates; both are owner-only. Removal deletes the declaration and its approvals
  in every space. Approval is
  per exact identity and space, for a subset of the declaration. Before
  approval, the page shows that exact identity, space, and each selected read
  and write kind. Effective
  access is the intersection of the current declaration and approval for that
  operation and space. Missing entries are refused. Widening a declaration
  does not widen an approval; withdrawal applies to the next call.
  Each card offers "Approve all requested": one `owner.approve` with
  exactly the declared read and write kinds the card shows, in the loaded
  space; the per-kind boxes and "Approve selected" remain for a partial grant.
  Nothing is approved before the click.
  A nonempty write approval grants direct self statements only when no write was approved in that space before the call; that is exactly when the card shows the notice. If a write was already approved, reapproval preserves the existing `self_state` value: off stays off and on stays on. Approving an empty write set turns it off; the next nonempty approval turns it on after the notice. A stored approval without `self_state: true` retains its existing read, agent statement and draft rights but cannot state or retract as `self`: those two calls return `self_state_not_granted` when the kind's write grant exists but this consent does not. Other grant refusals keep `not_declared` or `not_granted`. `owner.self-state-access(space)` lists upgraded identities; `owner.allow-self-state(space, identity)` upgrades an existing nonempty write grant on the page. Withdrawal removes both permissions. Not protected A1.1 (accepted): downgrading to 0.2.0, withdrawing access there, then approving it again drops direct self statement consent on the next 0.2.1 update; this is the safe direction. Not protected A1.2 (accepted): the 0.2.0 page has no attribution fields and can show a mod direct self statement as person-made; updating to 0.2.1 restores its authenticated attribution. This flag lives in the same per-identity grant shard and is checked on every self write attempt, including retry.
- `subject(space, type, title, body, refs) -> id`, `get(id)`; `state(space,
  subject, kind, value, basis, prov, voice)`, `draft(space, subject, kind,
  value, basis, prov, voice)`, `retract(space, subject,
  kind, voice)`; `current(space, kinds, subjects?) -> list<attitude>`;
  `drafts(space)`; `claim(space, worklist, item, ttl)`, `claims(space)`;
  `history(space, kinds, subjects?)`; `relay-role(space, name, item, value,
  request)` and `relay-role-labelled(space, name, item, value, request, label)` (section 5).
  Subject types and worklist names use canonical kind IDs too. `get(id)` resolves
  its stored space and kind before checking access. `current` and `drafts`
  omit entries whose subject's stored space or kind the caller has no read grant for.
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
  this call did not change (no migration).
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
- `api.state-as` and `api.retract-as` are additive direct mod calls for local spaces. `voice` is the choice `self` or `agent`, not an arbitrary voice string; `named-mod?` is an optional full mod identity in the host's ASCII slug grammar, recorded as the caller's unchecked claim. The host caller always stamps `prov.capability`. Self requires the separate `self_state` grant above. Both calls refuse shared spaces before writing, even for `self`. `state-as` refuses caller supplied sources beginning `agent-assisted:` in either voice; only the page's draft confirmation may write that source. An agent call without a named mod uses `agent:<caller identity>`; one with a named mod uses `agent:<caller identity>/for:<named mod identity>`, which cannot become a role or another caller's voice. Both still require the kind write and subject kind read grants. The old `api.state`, `api.retract` and `api.draft` keep their signatures and behavior.
- `api.replace-agent-set(space, within, kinds, entries, named-mod?)` replaces the exact agent voice of the authenticated caller in one local space for listed kinds on subjects whose first immutable ref is `within`. The caller gets the same derived voice and unchecked named-mod claim as `state-as`; `self` is not accepted. The call checks read on `within`'s kind, write on every listed kind, and read on each subject touched, including retractions. It rejects a shared space, unknown `within`, out-of-bound subject, unlisted kind, repeated subject/kind, more than 1024 entries, and a source beginning `agent-assisted:` before staging any write. Empty entries retract all current statements of the listed kinds in the bound; unlisted kinds remain. One attempt reads the space once, compares current value, basis and source, then stages one transaction for changed and missing entries. A successful changed transaction emits one bare `changed`; an identical set stages nothing and emits none. Its result has ordered current ids and counts `stated`, `retracted`, `unchanged`. `state-as` in agent voice likewise keeps an identical current id and `retract-as` in agent voice succeeds if absent, both without a write or event. Self and old C1 calls retain their behavior.
  A v2 set save stages access, index and the affected space shard. Subjects are immutable in this call, so their separate keys are neither read nor restaged; older layouts still use their migration save. The access key remains staged so a concurrent withdrawal conflicts and retries grant checks.
- Attitudes derives voice from the authenticated host caller identity and
  rejects a mismatched voice argument on the old calls. A direct mod call uses `agent:<full mod identity>`;
  a declared role uses `agent:<identity>/<role>/<profile>`, and `relay-role-labelled` extends that role voice with `/judge/<label>`. The authenticated caller still supplies `<identity>`. MCP agents reach a capability through its tools; C1 sees the
  capability's authenticated mod identity. The capability may state in its
  mod voice or draft for the participant, whose confirmation happens on the page.
- The participant calls `owner.confirm(space, decisions)` from the attitudes
  page. Capability callers cannot confirm, approve, withdraw, remove or list
  grants.
- Event `changed()` carries no space or kind: watane sends the same event values
  to every subscriber. `api.changed-spaces(marker?)` is the checked C1-SP read
  after that signal. It returns `change-set { marker, spaces, reread-all }`.
  The marker covers changes to C1 answers for subjects, attitudes, claims and
  member batches in a readable shared space. Roles, demo state and grants are
  re-read on every bare `changed` event; their changes do not advance a space
  revision. `spaces` contains only spaces in which the immediate caller currently has at
  least one declared and approved read kind. The marker is an opaque string to
  callers: it represents revisions of those readable spaces only, and is
  unchanged by writes into unreadable spaces. Several writes before a read
  leave every changed readable space in `spaces`. A missing, malformed or
  unrecognized marker, a marker more than 256 revisions behind in any readable
  space, or a new index epoch sets `reread-all` and returns all currently
  readable spaces. A changed read grant means either the set of readable spaces
  or the declared and approved read kinds of one of them changed; it likewise
  sets `reread-all`. Each new v2 index, including migration and a rebuild
  after a wipe, draws a 128-bit epoch from the host's secure
  `wasi:random/random@0.3.0` base WASI import. It does not derive the epoch
  from clock time. A rebuild replaces the old epoch. Older clock-derived
  epochs have the same 32-hex shape as the random epochs, so an existing index
  keeps its epoch until a rebuild. A rebuild with a fresh epoch makes an older
  marker request `reread-all`.
  An undeclared caller gets `ok` with no spaces. Storage
  failures return `state_unavailable` or `corrupt_store`; marker encoding can
  return `encode_error`. The bare event is unchanged.
  The caller must not infer the existence or activity of any other space from
  the result or marker (F-SAF-1).
- Local subject, attitude, claim and role-turn writes read access metadata,
  the caller's grant key, the shard index and only the affected space's attitude and metadata data. They stage
  updated access metadata, the index, that space's shards and its subject keys.
  The first write to a v1 home migrates
  its shards; subsequent local writes leave other shards and the v1 backup
  untouched. Global operations may read and rewrite the full data set.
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

## Not designed yet

- Per-subject log shards (section 2): not designed yet; the slice that removes the whole-space read cost designs them.
