# attitudes sharing: technical specification

How sharing realises its FUNCTIONAL: shared spaces, the batch, share and publish, fetch and check,
reads, the C10 interface and what it uses from watane. It holds section 8 of attitudes.

## 8. Sharing

A shared space is a space whose authors are its members, each on their own
watane home. Each member's attitudes in it travel as one signed batch per
share; every home that holds the same batches computes the same aggregates.
Sharing serves about three members, one convener, invites and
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
that readers refuse.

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
Known verification limit: a claim committed during a pending
signature has not been tested on the real host; `serve` has no signer and
contract fakes sign immediately. `tests/sharing_sign_claim.py` waits for a
controllable signing provider.
Known limit R8.1: a follow can change between the post-signing recheck and
the final state commit or publication; that short synchronous window remains.
Verification limit: unit tests reach the signed reload seam and a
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
"attitudes/<convener key>.<nonce>.batch")`. watane, not attitudes,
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
the person removes the space; the reasons stay visible. Removal is not designed yet.
Offer and refresh commit these writes through the bounded C1 conflict retry,
including their last-check updates. A repeated conflict returns
`state_unavailable`; the signed path in 8.3 does not retry.
If one member's ingest exhausts its retries during refresh, refresh still
commits the other members' check reasons, then returns `state_unavailable`.
The failed member receives no new check reason.
Known limit R8.2: an offer or refresh uses its call's followed-key
snapshot through all retry attempts. A follow change between that snapshot
and a later attempt can leave a newly untrusted batch accepted; a conflict
from another state writer must also occur. This is the class of R8.1.
Known limit R8.3: if `followed-keys.list` repeats a key, author,
proposed-member, signer roster filter and roster-removal checks use its first entry. The provider's duplicate-key behavior is
not specified here.
Known limit R8.4: refresh's per-member ingest retry does not recheck the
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

What sharing asks of watane (watane `V7`) is met by P16 and P17; no W4 (mod-defined kinds on
the data plane) is needed, and watane carries no attitude (Q3).

| Need | watane interface |
|---|---|
| sign a batch after the person's yes | `watane:host/identity-sign@0.2.0`: `own-public-key`, `sign(purpose, bytes) -> signed { asker, signature }`; message `watane/mod-sign/1` (log 4.4, P17) |
| write the batch file | `watane:host/picked-folder@0.2.0`: `write`, `read`, `%list` in one folder watane makes for the mod (host 6.12) |
| keys and locations of members | `watane:host/followed-keys@0.2.0`: `%list() -> list<followed-key { key, location, compromised }>` (P16) |
| fetch a member's file | `watane:host/followed-read@0.2.0`: `get(key, path) -> result<response { status, body }, error>`, a bounded GET beneath the base the person explicitly followed for `key`; the grant `followed-read` derives from the import, no `[http] hosts` (host 6.14, P21) |
| verify Ed25519 in the logic part | `ed25519-compact` `=2.6.1`, default features off, in watane-dev's allowlist (Q7) |

The host interprets no batch and verifies nothing: attitudes does. The
gate, CI and `wit/deps/watane-host/host.wit` use exactly watane
v0.2.0-rc.3 (`check.sh` refuses another `watane-dev`).

### 8.8 Previews and contract tests

A preview has no identity: `share`, `create-shared` and `invite` return
`no_identity` there, and the page says sharing needs the watane app with
the person's identity: a preview, or a home without the app, cannot share.
Contract tests use watane's fakes by their interface names:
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

## Decisions

Realises: F-SAF-3, F-SHR-4, F-SHR-5

| Rule in force | Reason | Cost to undo |
|---|---|---|
| Q3 Where the log lives when shared: each member's batch is a file at their followed location (8.3), never in the channel; watane carries no attitude and needs no W4. | watane stays a thin layer; the channel carries watane's own records. | A new carrier and a migration of held batches. |
| Q4 Public until private: a shared space is public; anyone who knows a member's location and the space id reads the member's batch. The page says so before the first share (F-SAF-3). Private spaces wait for watane's private channels. | watane has no private channel yet. | Low: a later private space is a new kind of space. |
| Q7 Where the Ed25519 check runs: attitudes verifies each batch in its logic part with `ed25519-compact` (pure Rust, default features off); the verifier's unit tests use RFC 8032 vectors. | watane remains a thin layer between the OS and mods: its host signs on request after confirmation, while the mod checks the result and all remote batches. | Medium: a host verifier and a new grant. |
| Q8 Which hosts a home fetches from: each automatic fetch reads beneath the base the person explicitly followed for that member, through watane's `followed-read` grant (P21), as in 8.4. A member that watane does not make eligible (a derived or invitation-only follow) is handed in by file through `owner.offer`. | A fixed host list would let a mod reach hosts the person never chose. | Medium: a grant change in every home. |

## Not designed yet

- Leaving a shared space, removal, re-invites and lenses over remote authors: not designed yet; the slice that builds each designs it.

## Open

- **Q2 Agent voices when shared.** Inside the participant's confirmed batch
  (the default), or a delegated key that publishes without asking.
  The second weakens a security check: the human decides.
