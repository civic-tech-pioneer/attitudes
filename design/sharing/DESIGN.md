# S396: sharing a space between three people (stage 5, design)

Design record for P18's design half: ST5 has three people, each on their
own watane, who rate one shared backlog in rating. Each sees every member's
ratings, the aggregate and the split, and a member who has not shared is
shown as missing. [SPEC.diff](SPEC.diff) is the proposed contract patch to
`design/FUNCTIONAL.md` and `design/TECHNICAL.md`, made against main after
S394 (which edited TECHNICAL 10) merged; `git apply --check` passes there.
It is not applied: the build slice applies it. No code changes here. Section numbers like "8.4" refer to the
proposed TECHNICAL 8 in the patch, which is the normative text. This record
gives the reasons, the checks against rating's needs, the security test and
the contract tests.

## 1. What watane gives, and its exact names

Every signature name and form below comes from watane. None is invented
here.

| Use | Source (civic-tech-pioneer/watane) | Exact form |
|---|---|---|
| Sign a batch | `slice/S390` (PR #429) at `498008b5`, `host/wit/host.wit`, host 6.12 | `interface identity-sign { enum error { no-app, no-identity, own-head-unconfirmed, compromised, refused, unavailable, invalid-request } record signed { asker: string, signature: list<u8> } own-public-key: func() -> result<string, error>; sign: func(purpose: string, bytes: list<u8>) -> result<signed, error>; }`, imported as `watane:host/identity-sign@0.1.0`, grant `IdentitySign` |
| The signed message | `slice/S390`, log/TECHNICAL.md 4.4 | ASCII `watane/mod-sign/1`, `00`, u16 BE asker length, asker, u16 BE purpose length, purpose, u32 BE payload length, payload. Pure Ed25519, 64 bytes. Purpose: 1–64 bytes of `A-Z a-z 0-9 . _ - /`, no empty `/` component. Payload: 0–65,536 bytes. |
| Domain separation | `slice/S390`, log 4.4 and dist 5.1.1 | The prefix differs from `watane/entry/1\0`, so no channel-entry verifier accepts a mod signature. dist asks the app for each signature: the person sees the asker, purpose, length and BLAKE3 digest. |
| Members' keys and locations | main, `host/wit/host.wit`; `spec/design/grants/PROPOSAL.md` | `interface followed-keys { enum error { no-app, unavailable } record followed-key { key: string, location: option<string>, compromised: bool } %list: func() -> result<list<followed-key>, error>; }`, `watane:host/followed-keys@0.1.0`, grant `FollowedKeys` |
| The batch file | main, `spec/design/grants/FOLDER.md` and `folder/SPEC.diff` host 6.12 | `interface picked-folder { enum error { bad-path, outside-root, not-found, not-regular, too-large, exists, not-empty, io } %list: func(path: string) -> result<list<string>, error>; read: func(path: string) -> result<list<u8>, error>; write: func(path: string, bytes: list<u8>) -> result<_, error>; remove: func(path: string) -> result<_, error>; rename: func(from: string, to: string) -> result<_, error>; }`, `watane:host/picked-folder@0.1.0`, grant `PickedFolder`: one empty folder that watane makes for the mod |
| Fetch | S406: watane v0.1.5-rc.1, host 6.14 (P21) | `interface followed-read { enum error { no-app, unavailable, not-eligible, invalid-base, invalid-path, too-large, timeout, failed } record response { status: u16, body: list<u8> } get: func(key: string, path: string) -> result<response, error>; }`, `watane:host/followed-read@0.1.0`, grant `FollowedRead`; no `[http] hosts`. Was: `wasi:http/outgoing-handler` with `[http] hosts` (main, pkg 4.5, host 6.8) |
| Fakes | `slice/S390` host 2.6 and dev; main dev 8.1; FOLDER.md | `identity-sign` fake: `own-public-key` → `{"ok":"<key>"}`, `sign` → `{"ok":{"asker":…,"signature":[64 u8]}}` or `{"err":"<e>"}`; with no fake, both give `no-identity`, and a preview never has an identity. `followed-keys` fake: `list` → `{"ok":[{key,location,compromised}]}`, `[]` by default. `picked-folder`: with no fake, Harness uses the disposable preview root. |

The S390 spec adds a limit that this design must meet: "A mod verifies
signatures itself: a logic part's allowlist has no Ed25519 crate yet, so a
page verifies with WebCrypto Ed25519, or a later slice adds a reviewed
crate to the allowlist." watane-dev's allowlist on main and on `slice/S390`
holds only `wit-bindgen`, `serde` and `serde_json`. This design keeps the
check in attitudes' own code and leaves where it runs to Q7 (section 9).

## 2. Decisions

Each decision stays inside attitudes and can be undone before the build
slice ships, unless it says otherwise.

- **D1 Snapshot batches.** A batch holds the member's whole current state
  in the space, not a delta. A static host keeps one file, so a reader that
  missed batches loses nothing, and current = newest per author needs no
  merge. Cost: each share re-sends everything, within P17's 64 KiB payload,
  which fits ST5 (about 30 items, 3 dimensions, one voice per member). Larger
  spaces need several files per batch: a later form version.
- **D2 No clock in the signed bytes.** Order is `seq` alone, and the same
  state encodes to the same bytes. A golden payload can then be signed in
  advance, as the constant `identity-sign` fake requires. "When each
  shared" is `seen`: when this home first accepted the batch. An author's
  clock would be a claim nobody can check anyway.
- **D3 One purpose, one form.** Every batch is signed under the purpose
  `attitudes/space-batch/1`, and the payload starts with version byte
  `01`. Invites travel inside the convener's batch (its roster), so there
  is no second signed form and no extra confirmation. Joining signs
  nothing; a member's first share makes them visible.
- **D4 The space id names its convener.** The id is
  `shared:<convener key>.<nonce>`, with the nonce drawn on the page. The
  roster is therefore checked against a key that the joiner already follows.
  The nonce comes from the page because the logic has no random source of
  its own (subject keys today come from a counter). It needs uniqueness, not
  secrecy: a reused nonce under the same convener is `space_exists`, and the
  file path includes the convener key, so two conveners cannot collide.
- **D5 Subjects are namespaced by their maker.** In a shared space C1 mints
  `<kind>:<own key>.<n>`, and a batch may carry only subjects with its own
  author's prefix. The counter ids used today (`<kind>:<n>`) would collide
  across homes, and without the prefix rule one member could shadow another
  member's subject. Subjects travel with their maker (F-SHR-9). Cost: if the
  maker of a subject has no held batch, others' attitudes on it read with
  `get` → `none`. Content-hashed subject ids (deliberation's claims) need a
  later rule.
- **D6 A shared space reads only published batches, its own included.**
  `api.current` returns the held batches, never local pending changes, so
  two homes that hold the same accepted batch bytes per author and exclude
  the same authors compute the same aggregates (A4, F-AGG-1). Equal `seq`
  with other bytes is S7. `sharing.pending` shows what the next share would
  add, for the kinds the caller may read.
- **D7 Only the participant's voice is shared** (the sketch: "Agent
  voices in a shared space are not needed (Q2 stays open)"). Every attitude
  of a batch is `self`; the decoder refuses another voice. In a shared
  space C1 refuses `state` in an agent voice (`agent_voice_not_shared`), so
  nothing is stated there that no batch could carry; agents draft, and a
  confirmed draft travels as `self` with its `agent-assisted:` source. The
  form keeps its `voice` field for whatever Q2 decides.
- **D8 Hosts are a release list, with a manual way in.** `[http] hosts` is
  fixed at packaging. For ST5 the build slice lists the three members' hosts
  (Q8). `owner.offer` accepts a file handed in by the person and applies the
  same checks, so the transport is never what is trusted. Contract tests use
  it, because they have no network. Superseded by S406: the fetch reads
  beneath each member's explicitly followed base through watane's
  `followed-read` (TECHNICAL 8.4, Q8); `owner.offer` stays the manual way in.
- **D9 Equivocation excludes.** Two different batches with the same `seq`
  from one author mean a cheating or broken home. The author is excluded,
  and the reason is shown.
- **D10 Batch bytes live in their own state key**
  (`attitudes-v2-batch:<encoded space>:<author>`), raw. In the v1 JSON they
  would grow 3–4 times (R1.2) and eat into its 4 MiB limit.
- **D11 `share` states as `self`** for its caller. The person's yes in the
  watane app is the source guarantee (Q6 as decided and later sharpened:
  "checking is the mod's"). The participant voice therefore reaches other
  mods only through a P17 signature. That is F-AGT-6's condition, and D20
  asks for it ("a person states as themselves and shares in one participant
  confirmation"). The residue is S2 (section 6): **the human should see
  this line**, because the yes covers a digest, not the values.
- **D12 Rosters only grow.** A convener batch whose roster drops a key
  earlier rosters held is refused (`roster_shrunk`), because removals come
  after ST5. Membership is the union of the convener's accepted rosters.
- **D13 A share stays within the caller's kinds** (F-SAF-1, per kind).
  A batch is a snapshot of every kind, so a share by a capability builds it
  from two parts: for the kinds the caller may write (its share scope), the
  local current attitudes and subjects with its changes; for every other
  kind, the member's newest batch unchanged. A capability with a grant for
  kind A thus never publishes kind B's pending change, nor drops kind B's
  shared attitudes. `sharing.pending` takes kinds and returns only approved
  reads. Rewriting the batch file (`publish`) is an owner call, because the
  file carries every kind. `members`, `spaces` and `refresh` expose keys,
  states and `seq`, never an attitude, and need a read of some kind in the
  space.
- **D14 A share writes nothing until its signature is verified.** The
  batch is built in memory; size, sign and the self-check come first; then
  one state write appends the changes to the local log and stores the
  batch. A refusal, a missing identity or an oversized batch leaves the
  local log, the pending changes and the held batches as they were.

## 3. Flows

**Convene.** Page: `owner.followed()` lists keys, and the person picks two.
Then `owner.create-shared("Q1 backlog", nonce, [bob, cleo])`. Logic:
`own-public-key()`, then convener batch `seq` 1 with the roster, then
`sign`. The app asks Alice once. Logic verifies the signature under her own
key, stores it, writes `attitudes/<alice>.<nonce>.batch` in the folder,
and returns the space id. The page shows the invite text, the space id, and
where the file goes: copy the Attitudes folder's `attitudes/` next to your
published channel. Adding Dan later: `owner.invite(space, [dan])`, a new
convener batch, one more yes.

**Join.** Bob pastes the invite. `owner.join` checks the form and that the
convener's key is followed with a location, stores the space as joining,
and fetches. A fetched convener batch that passes 8.4 and names Bob's key
makes the space joined. If Bob's host list does not reach Alice's host,
Bob hands in her file (`owner.offer`).

**Share.** Bob's rating page:
`sharing.share(space, [state{item, score, [7], "opinion", ""}])`. Logic
checks the grants and builds the payload in memory, writing nothing yet:
for rating's kinds, Bob's local current `self` attitudes with the change
applied and the subjects he made; for any other kind, what his newest batch
held. `seq` is his newest + 1. Logic asks for a `sign`, and Bob says yes
once. Logic verifies, then in one state write appends the change to his
local log and stores the batch; then it writes the file and emits
`changed`. On a no, the call fails `refused`, and his log, pending changes
and held batches are as before (D14).

**Fetch.** A page, on load or on "Fetch now", or rating, calls
`sharing.refresh(space)`. Logic reads `followed-keys.list()` once and does
one GET per other member. Each result goes through the checks of 8.4 and
becomes a member state. Any accepted batch emits `changed`.

## 4. The form, with golden vectors

The form is 8.2. Two goldens show its bytes; the build slice regenerates
them with an Ed25519 implementation independent of the logic's (Python
`cryptography` here) and stores them in `tests/fixtures/sharing/`. The
same generator reproduces watane's own P17 golden of log 4.4 (asker
`local/signer-holder`, purpose `attitudes/vote`, payload `yes`, signature
`b353eb59…bd08c00`), which checks the message bytes against watane's.

Keys (RFC 8032 test seeds; z-base-32 as in watane's `log` 4.1, test 1 equal
to watane's key text golden):

| Seed | Public key (z-base-32) | Role |
|---|---|---|
| test 1 | `47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy` | member (Bob) |
| test 2 | `8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy` | convener (Alice) |
| test 3 | `9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o` | member (Cleo) |

Space `shared:8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.00112233445566778899aabbccddeeff`,
asker `local/attitudes` (Harness's transport identity), and purpose
`attitudes/space-batch/1`.

- `convener-1`: Alice, `seq` 1, roster title `Q1 backlog` with test 1 and
  test 3, one subject
  `local/rating#rating.item:8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.1`
  (kind `local/rating#rating.item`, title `Ship weekly`, empty body, no
  refs, capability `local/rating`), no attitudes. Payload 422 bytes, file
  525 bytes. Signature
  `345e937cb01317bcb1fc8376467608bccb47790c5be4b42f5cdef0050cb8c381e4ddfbc3b0f77a7f47efaf1d6c241e59ef2dd860063d484bb1a2e0bae365a10f`.
- `member-1`: Bob, `seq` 1, no roster, no subjects, and one attitude: voice
  `self`, that subject, kind `local/rating#rating.score`, value `07`,
  basis opinion, capability `local/rating`, empty source. Payload 296
  bytes, file 399 bytes. Signature
  `b6dcf7efa080b8e6c8f52afcf2e46bcddc08ea465937b686b8cc3b6fe1d95286823261ae39016d72cc04f7b559e2b12aa99bd919e5ffeb5aa72376e5740c130c`.

`member-1`'s payload, in hex:
`01 005c` + the space + `0034` + Bob's key + `0000000000000001 00 0000 0001`
+ `0004 73656c66` (`self`) + the subject id + `0019` + the kind + `0001 07
00 000c` + `local/rating` + `0000`.

The build slice derives the remaining goldens from these two by single
edits: `convener-2` (roster plus Dan), `convener-2-shrunk` (Cleo dropped),
`member-2`, `member-1-flipped` (one payload bit changed),
`member-1-other-space` (another nonce, signed), `member-1-as-cleo` (author
Cleo, signed by Bob), `member-1-equivocal` (`seq` 1, value `08`, signed),
`member-1-asker` (asker `local/other`, signed), `member-1-noncanonical`
(two attitudes out of order, signed), and `stranger-1` (a key outside the
roster, signed).

## 5. C10 against rating's needs (D20)

C10 is the `sharing` interface and the six owner calls of 8.6. C1 `api`
keeps its signatures; on a shared space, `current`, `get` and `history`
read the held batches (8.5).

| D20 need | C10 | Check |
|---|---|---|
| the members, with whether and when each shared; a missing or silent member marked | `sharing.members(space)`: per member `key`, `convener`, `this-home`, `state` (`shared`, `silent`, `missing`, `excluded`), `seq`, `seen`, `reason` | met; "when" is `seen` on this home (D2) |
| every sharing member's current ratings, newest by author, with author, voice, basis, state and provenance, verified before rating sees them | `api.current(space, kinds, subjects?)` returns only accepted batches; `author` = member key, `voice` (always `self`, D7), `basis`, `state` = `stated`, `prov` = batch capability and source, `seq` = batch | met; nothing unverified or pending enters (D6, 8.4) |
| the same aggregate and lens contract over the members, equal to the last digit on every install | the aggregate contract is unchanged, over `api.current`; output is sorted and deterministic; `members` gives each author's `seq` | met for homes holding the same batch bytes and exclusions; S1 and S7 are the limits |
| a person states as themselves and shares in one participant confirmation | `sharing.share(space, changes)`: `self` statements plus the share, one `identity-sign.sign`; it sends only rating's own kinds (D13) | met; S2 is the limit |
| rating hears when a member's new batch arrives | `changes.changed()` after `refresh`, `offer` or `share` stores a batch | met once someone calls `refresh`; there is no push or timer in ST5 (rating's page calls `refresh` on load and on demand) |
| the scale and its entries reach every member, also one who joins later | subjects travel in their maker's batch (D5); rating makes the scale and entries as subjects in the shared space, and the convener shares once | met; a value outside subjects (for example a scale's range) must sit in the subject's body |

**The WIT is parsed, not only read.** The three `wit` blocks of 8.6 were
added to a copy of `wit/` (`sharing` after `changes` in `attitudes.wit`,
the owner lines inside `owner`, `export sharing;` in the world) and
resolved with `wit-parser` 0.262, the copy vendored by watane-dev 0.1.3
that `wit-bindgen` 0.63 uses: `Resolve::push_dir` on the folder, then
`select_world("attitudes")`. It resolves: the world exports `api`,
`sharing` and `owner`; `sharing` has 8 types (with `attitude` used from
`api`) and 5 functions, `owner` 15 functions. Round 0's text did not:
`own` is a WIT keyword, `followed` named both a record and a function,
and `attitude` and `shared-batch` were used without `use`. The build slice
compiles the same WIT through `wit-bindgen` (section 7).

## 6. Security test (TECHNICAL 10)

The attacker is a member, a stranger, or a static host or network between
homes. The checks are those of 8.4, in that order. Each row is a
build-slice contract test over `owner.offer` with a golden from section 4.

| Attack | Protected? | By | Test |
|---|---|---|---|
| Forged batch: bytes signed by no member, or altered after signing | yes | step 6, signature under the author's followed key | `member-1-flipped` → `bad_signature`, held batch unchanged |
| Altered file on a static host | yes | step 6 | the same; the member shows `silent` with `bad_signature` while a good batch is held |
| Replayed older batch | yes | step 8, `seq` | `member-1` after `member-2` → `stale`, `member-2` kept |
| Reordered delivery | yes | step 8 keeps the highest `seq`; snapshots make order irrelevant (D1) | `member-2` then `member-1` gives the same state as `member-1` then `member-2` |
| Foreign-space batch: a real signed batch of another space | yes | step 3, the space id is inside the signed payload | `member-1-other-space` → `foreign_space` |
| Signature made for another mod or purpose | yes | step 1 asker equals the space's; step 6 rebuilds the message with the fixed purpose; log 4.4 domain prefix | `member-1-asker` → `asker_mismatch`; a watane channel entry signature cannot verify (different prefix) |
| A member impersonating another | yes | step 4 author = expected key; step 6 under that key; voices are scoped to the batch's author; D5 subject prefixes | `member-1-as-cleo` (author Cleo, signed by Bob) → `bad_signature`; Bob's genuine `member-1` served at Cleo's location → `wrong_author` (a unit test of the fetch path); a subject with another member's prefix → `form` |
| A stranger | yes | step 4 (offered) and step 7 membership, from the convener's signed rosters | `stranger-1` → `not_member` |
| A member this home no longer follows, offered by hand | yes | step 5, the author must be in `followed-keys.list()` | the fake drops Cleo from the followed list; her valid signed batch offered → `not_followed`, her held batch unchanged |
| A capability crossing its grants: read or share another kind | yes | D13, 8.3 and 8.6: per-kind reads, the share scope, `publish` owner-only | a fixture granted kind A only, with a kind B change pending: `pending(space, [B])` → `not_granted`; its `share` gives a batch whose kind B part equals the previous batch, and B stays pending |
| A refused or failed share leaving partial state | yes | D14 staging | `sign` → `refused`, then `no-identity`, then an oversized batch: each fails, and the local log, `pending` and `current` equal their values before |
| The convener silently removing a member | yes, refused | step 7 `roster_shrunk` (D12) | `convener-2-shrunk` → `roster_shrunk` |
| Equivocation: two batches with one `seq` | partly | step 8 excludes the author on homes that see both | `member-1-equivocal` → `equivocation`, author `excluded`; S7 |
| A compromised member key | yes, once watane flags it | step 5, `compromised` from `followed-keys` | the fake marks Bob compromised → `excluded` |
| A static host withholding newer batches | no | S1 | — |
| Non-canonical bytes giving two meanings | yes | step 2, strict decoder | `member-1-noncanonical` → `form` |
| Oversized response | yes | the 66,000-byte cap before parsing | unit test |
| A capability inserting values into the person's batch | no (S2) | the yes covers the digest; the share carries only the kinds the capability may write (D13) | — |

The "Not protected" lines S1 to S7 are in the patch's section 10, with a
new boundary, **Shared batches**, that names the files holding these
checks: `logic/src/sharing/`, `logic/src/lib.rs`, `wit/world.wit`,
`wit/attitudes.wit`, `mod.toml`, `tests/sharing*.json` and
`tests/fixtures/sharing/`. The build slice gets the adversary.

## 7. Contract tests and previews

Files planned for the build slice, each with the fakes
`watane:host/identity-sign` (`own-public-key` → test 1 or test 2,
`sign` → the golden's signature and asker `local/attitudes`),
`watane:host/followed-keys` (the other two keys, with locations on a listed
host), and Harness's disposable folder for `watane:host/picked-folder`:

- `tests/sharing_convene.json` (F-SHR-1, F-SHR-3, F-SHR-4): as Alice,
  `create-shared` with nonce `00112233…eeff` → the golden space id; the
  file read back through the folder equals `convener-1`; `members` lists
  Bob and Cleo as `missing`; `sign` → `{"err":"refused"}` →
  `create-shared` fails `refused` and `sharing.spaces` stays empty.
  `export sharing` in the world and every C10 call are exercised here, so
  the build fails if the WIT of 8.6 does not resolve.
- `tests/sharing_member.json` (F-SHR-2, F-SHR-3, F-SHR-6, F-SHR-8,
  F-SHR-9): as Bob, `join` → joining; `offer(convener-1)` → joined, the
  subject readable by `get`; a granted fixture capability calls `share` with
  value `07` → `seq` 1, and its file equals `member-1`; `api.current`
  returns that attitude with author Bob's key; an ungranted caller →
  `not_granted`; `sign` → `no-identity` → `no_identity`; `state` in an
  agent voice → `agent_voice_not_shared`; the per-kind and staging rows of
  section 6.
- `tests/sharing_checks.json` (F-SHR-5, F-SHR-7, F-SHR-10): every row of
  section 6, each asserting the error code and that `members` and `current`
  are unchanged.
- `tests/fixtures/sharing/`: the goldens and their generator.

In a preview, `share`, `create-shared` and `invite` give `no_identity`, and
the page says that sharing needs the person's watane identity. A real
three-home run, on watane 0.1.4 with C9's tests passing there, is ST5's
acceptance, not this design's.

## 8. The page

The attitudes owner page gains a "Shared spaces" section, which needs a
canvas before the build slice (TECHNICAL 6, Design first):

- **Make a shared space.** A title, followed keys to tick, and the line "A
  shared space is public: anyone with a member's web address can read what
  they share." One primary action: "Make and share". The app's prompt
  follows.
- **Join.** An invite field and "Join".
- **Per space.** The invite text to copy; members with a round mark and
  their state in words ("shared, batch 2, received 12:40", "missing: not
  shared yet", "silent: their host did not answer", "excluded: two
  different batches numbered 3"); "Fetch now"; "Share" with the count of
  pending changes; "Give a batch file"; and where the file goes. The
  state is never shown by colour alone.

## 9. Questions

- **Q7 (to the deputy; an interface with watane).** Where Ed25519 runs.
  Recommended: in the logic part, with `ed25519-compact`
  (`default-features = false`, no build script or proc macro, the oracle
  of watane's own log 4.4 test) added to watane-dev's allowlist. The
  alternative is page WebCrypto with the verdict handed to the logic, which
  accepts batches only while the page is open and puts verification
  outside the store. Undo: cheap before the build slice. The checks and
  goldens do not change.
- **Q8 (to the deputy).** Which hosts. Recommended: the three members'
  channel hosts, named before the build slice, plus `owner.offer` for
  everything else. A watane grant to fetch followed locations would remove
  the list; that is a later ask, not needed for ST5.
- **D11/S2 (to the human, through the deputy).** Whether a P17 yes, which
  shows a digest, is enough for a capability's `self` statements. The
  alternative, statements as drafts confirmed on the attitudes page, breaks
  D20's one confirmation.
- Q2 stays open: a shared space carries no agent voice in ST5 (D7).

## 10. What the build slice does, and waits for

It waits for S394 to merge (TECHNICAL 10), for Q7, for watane-dev with
`identity-sign` and `picked-folder` fakes in Harness (FAKES-AHEAD), and
for a canvas for section 8. Then it applies SPEC.diff and does the work in
this order: the form and its decoder with the goldens; verification; the
store and reads (8.5); `sharing` and the owner calls; fetch; and the page.
Its tests cite F-SHR-1 to F-SHR-10, F-AGT-6 and F-SAF-3.

Left out, as the sketch says: leaves, removals, re-invites, lenses over
remote authors, agent voices in a shared space (Q2), and any rating code.
