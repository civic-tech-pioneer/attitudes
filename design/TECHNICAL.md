# Attitudes: technical specification

How the attitude layer is built where its capabilities meet: its parts, the map to the
capabilities and the sections each holds, the security boundaries, and the decisions that span
them. A unit numbers its sections once across this index and its capabilities, so `TECHNICAL n.m`
names one place.

## 1. Two parts

Realises: – (the parts every requirement is built from; V6 engine behind a contract)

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
  The named people-first choice is additive to the copied `Selection` enum; pinned copies keep their existing behavior until consumers update.
  Watane mods cannot link
  local crates outside watane-dev's allowlist, so the source is copied
  verbatim with a checked origin commit.
- **The runner** `runner/`: a Watane v0.2.0 signed-release test host with a CLI and JSON ready line used by sibling gates. Its interface is described in `runner/README.md`.

```
capability mods ── draft/state/read ──► attitudes (store, lenses, events)
      │ checked source copy
      └── attitudes-agg (contract; recompute engine; later the incremental one)
```

| Capability | Sections | Code | Depends on |
|---|---|---|---|
| [store](store/TECHNICAL.md) | 2, 3, 5, 6, 7 | `logic/` (except `sharing/`), `ui-src/`, `ui-kit/` | the agent layer (roles), watane's host |
| [aggregates](aggregates/TECHNICAL.md) | 4 | `attitudes-agg/` | nothing: it is a pure function of what a capability read |
| [sharing](sharing/TECHNICAL.md) | 8 | `logic/src/sharing/`, `ui-src/src/SharedSpaces.tsx` | store (subjects, current attitudes, grants), watane's signing, followed keys and folder |

Aggregates depends on no other capability; sharing reaches the store only through its state and grants.

## 9. Open questions

- **Q5 One store or per capability.** Default one `attitudes` mod, so
  subjects travel (V2). Per-capability stores would need a cross-mod
  subject scheme instead.

## 10. Security boundaries
Not protected S608 A1.1 (residual of S601 A1.1): a home whose v2 index was made by S601's code keeps its clock-derived epoch until a rebuild; a declared reader can recover when that index was made.

Realises: F-SAF-1, F-SAF-2, F-SAF-3, F-SHW-1, F-AGT-1, F-AGT-2, F-AGT-3, F-AGT-6, F-AGT-7, F-WRK-3, F-WRK-4, F-SHR-3, F-SHR-5, F-SHR-6, F-AGG-4

Not protected: after local v2 writes, the untouched `attitudes-v1` backup is stale, so a downgrade reads old subjects, attitudes and claims. After a downgrade then re-upgrade, grants withdrawn under the old version count again from stale v2 keys until the next write, and C1-SP markers may miss changes made under the old version.
Not protected: an owner who deliberately crafts two long space names or subject ids whose digests collide can make their own home unwritable (`state_key_collision` on every save).

Not protected R4.1: the owner may deliberately mark a space containing live
attitudes as a demo. Its recorded and live attitudes then enter the same
aggregates; the replay remains labelled `recorded`.
Not protected R4.2: an owner-picked cassette can name another capability's role;
the owner can replay it in a space they marked demo, using a file they chose.
Capability replay is confined to its own created item and enabled role in a
space without live attitudes.
Not protected R2.4 (as W6.4): if several enabled
roles share an item kind, the owner page's demo row claims under the first in
identity order.
Not protected A2.1: space names with outer whitespace made by an earlier page that kept them untrimmed are
not reachable from the owner page after it trims names; Remove revokes their
approvals in every space.
Not protected R2.1: linked names with other default-ignorable fillers
and lookalikes, including U+3164, U+FFA0, U+115F, U+2800, U+034F, U+FE0F,
inner U+2028 and homoglyphs, can open a different space that looks similar.
Not protected S554 R1.1 (S561 A2.1): a convener's signed roster title (up to 1024 bytes) sits inside
the page's join status sentence, isolated with `<bdi>`, and forms the space row heading (its own
block), so it can still read like the page's advice; nothing is granted, signed or retracted without
the owner's own action.
Not protected S565 A1.1: overlapping background reloads for spaces with the same title (or both untitled) can clear a later
join's label; a later error then loses only its "Joined" context.
Not protected R2.3: linked `subject` and `kind` are not screened
for control or format (Cc/Cf) characters; the link values are only compared,
never displayed.
Not protected R3.1: if a capability writes while the owner
retracts, the refresh can steer focus to another row; no attitude is changed
without the owner's separate click or key press.
Not protected (as R3.1): after an outside replacement, focus moves to the replacement's Retract without the key guard; a key press repeated at once can retract it.
Not protected R2.2: a crafted link can show the fixed missing-target note
or highlight a current attitude beside Retract. Nothing is retracted without the owner's click.
Not protected A2.2: a capability could make `api.roles` fail and hide enabled
roles on the owner page. The page reports the failure and keeps draft and access
actions available; Withdraw and Remove still clear role enablement.
Not covered: a host call that never returns leaves every owner action disabled
until the page is reloaded.
Not covered A3.1: a refresh response that arrives after a newer one can show stale
drafts until the next change or Load. Nothing is lost or wrongly stored, and owner
actions stay gated by the loaded space.
Not covered A3.2: if a linked space's `history` call throws after its drafts load,
the page treats the link as unloadable: it notes that the space could not be opened and shows
`default`. Nothing is stored; loading the space by name opens it.
Not protected: inside-view ids are truncated; ids with a long shared prefix can look alike;
the full id is in the node title.
Not protected R4.3: owner-replayed `recorded` attitudes of any identity do not
close the capability replay gate; they are not live under section 6.
Not protected A1.3 (accepted): 0.2.0 treats recorded `agent:<identity>/for:<named mod>` attitudes as replay data. After a downgrade, a demo space whose only live rows are these statements can pass the capability replay gate.
Not protected R4.4: an owner retraction in a demo space counts as live, so
one-click capability replay is refused until the demo is reloaded. A granted
capability can also infer whether other capabilities' kinds have live attitudes
in its approved space from `live_attitudes_present`.
Not protected R3.3: attitudes does not verify the provider of a verdict
relayed through `relay-role`, nor its request id. The relaying capability
answers for both; the voice is in that capability's own namespace
(`agent:<identity>/<role>/<profile>`), its role is one the participant enabled
in the space, and it can never be `self`.
Not protected S626: a faulty or hostile mod with the person's explicit direct self statement approval can state as the person in a local space without proof of that action. A mod it names as the party it acts for is also its word, not checked by attitudes. The reader sees the authenticated stating mod and the named mod separately.
Accepted S661 A1.1: a mod's unchecked for-mod claim can be chosen to shorten like another publisher's mod name. The exact voice remains under Full voice; the actor's authenticated key is separate. This is the S626 named-mod decision's class.
Accepted S661 A1.2: a draft's subject title is the proposing mod's text and can imitate page wording. The proposer line remains visible. This is the class of S561 A2.1 and S554 R1.1.
Accepted S661 A2.2: a mod that repeatedly re-declares keeps its own approval card marked and causes a refresh for each change. Other cards remain actionable; an installed mod can only block its own approval this way.
Accepted S661 A3.2: a change to another card can shift the layout between two clicks so the second click lands on a different approval control. The mod cannot see the click; this is a race of the same class as A2.1.

- **Caller grants (F-SAF-1).** `logic/src/access.rs`, `logic/src/history.rs`, `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, `runner/src/main.rs`, `tests/s648_served.py`, `ui-src/src/App.tsx`, and `ui/` hold the declaration, approval, read and write restrictions. The host keys `attitudes-v2-access`, `attitudes-v2-grants:<encoded identity>` and `attitudes-v2-meta:<encoded space>` hold declarations, per identity approvals and per space role and sharing metadata respectively; their migration and every read must retain per identity and per space enforcement. A change to these files must retain that enforcement. C1-SP's checked change read and its marker must reveal only spaces the immediate caller may read.
  The release runner installs built folders under host-signed publisher identities, or as local folders, and serves the same host calls. For a signed release, a null dependency pin becomes the publishing key. A cross-publisher provider is missing unless `--pick-providers` passes an explicit host Bind. The flag picks for every missing provider, including an explicit publisher pin whose key was not supplied, as a person can in the app; without it, explicit pins stay exact. `--home` retains state and publisher keys across builds of the same identity; an unkept home lives under `TMPDIR` and is removed on stop. The served test checks exact identity grants, same-slug separation and hardcoded local kinds. Neither packaging nor a host binding changes the caller identity that attitudes receives from the host. Accepted runner limits: its source-less package omits `logic/` and `tests/`, so a later publish can refuse content that this runner did not pack (A1.1); it approves all grants without withholding, which suits the current stack with no optional grants (A1.2); SIGKILL can leave a temporary home for the OS to clear (A1.3).
  Not protected S626 A1.1: `api.attributions` exposes the stating mod and optional named mod for every readable log entry, including superseded and retracted entries and kinds whose history the caller cannot read. Readers may learn who made a past entry or when the owner retracted it.
  Not protected R4.4: C1-SP revisions are per space, not per kind. A capability with one approved read kind can infer that another kind changed in the same readable space.
  Known limit R10.1: a caller who can read a worklist learns whether its active claim belongs to a live role turn.
- **Demo replay gate (F-SHW-1).** `logic/src/lib.rs`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, `tests/s648_served.py`, and `tests/fixtures/consumer/` hold the capability's own-item, own-role, enabled-role, no-live-attitude checks and the `recorded` stamp. Owner replay is a separate page-only path.
  The role and both grants are checked before C1 reads the space's log or subjects.
  Not protected R4.5: capability replay needs no demo mark; recorded attitudes remain in aggregates.
- **Offline page (F-SAF-2).** `tests/offline_s384.py`, `tests/offline_s384_test.py`, `tests/role_mock.py`, and `ui/` hold the check that the built page makes no remote request.
  The static asset scan catches known remote URL forms in the built page but is a heuristic. The real-host replay aborts every non-local HTTP request and records every non-local WebSocket connection; either fails it. A remote WebSocket does not connect at all: the host's `connect-src` refuses it, and the replay asserts that refusal itself: it passes only on a `securitypolicyviolation` event with `effectiveDirective` `connect-src` whose `blockedURI` is the socket's URL, and fails, with what happened, on a constructor exception or on no event within the wait.
  Not protected R1.4: the static scan misses other shapes of a remote URL (concatenation around `//`, a quote inside the URL, `${}` in a template literal, `https:host`, encodings such as `\x2f` or `atob`); only the replay of the paths it drives catches them.
- **Voice and confirmation (F-AGT-1, F-AGT-2, F-AGT-3, F-AGT-6).** `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `tests/conformance.py`, `tests/core.json`, `ui-src/src/value.ts`, `ui-src/src/App.tsx`, and `ui/` hold authenticated voice attribution, separate direct self statement consent, and owner only confirmation.
  Labelled judge relays in `logic/src/lib.rs`, `wit/attitudes.wit`, `tests/conformance.py`, and `tests/fixtures/consumer/` remain under the authenticated caller's identity and its declared, enabled role. A label cannot contain a voice separator. The capability claims which upstream caller belongs to each judge label.
  Voice uniqueness across mods assumes the host identity grammar has exactly one `/`; a host change allowing a second `/` would require this boundary to be revisited.
  Not protected F-AGT-1: `enable-role` binds identity and name, not the declaration shown; a redeclaration between render and click is not protected.
- **Role claim lifecycle (F-WRK-3, F-WRK-4, F-AGT-1).** `logic/src/lib.rs`, `tests/role_mock.py`, and `tests/fixtures/aggregate/` hold the claim before C5, its release after completion or observed failure, and the default dropped-import probe. A cancelled call marks its turn dead in memory; live calls ignore its claim (section 5).
- **Shared batches (F-SHR-3, F-SHR-5, F-SHR-6).** `logic/src/sharing/`, `logic/src/lib.rs`, `wit/world.wit`, `wit/attitudes.wit`, `mod.toml`, `wit/deps/watane-host/host.wit`, `tests/sharing*.json`, and `tests/fixtures/sharing/` hold the batch form, the share and its one confirmation, its share scope and staging (8.3), and the checks of 8.4: strict form, asker, own space, expected author, followed and not compromised, signature under the followed key, roster, and order by `seq`. A fetch asks watane's `followed-read` only for a followed, uncompromised member with a location, by that member's key and the fixed batch path; watane chooses the base. A change to these files must keep every check, in that order, before a batch is stored or read, and keep every C10 read and share within the caller's approved kinds.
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

## Decisions

Realises: F-AGT-6

| Rule in force | Reason | Cost to undo |
|---|---|---|
| Q6 Who guarantees a statement's source: the guarantee comes from where the participant interacts, the watane app, which asks the person before each P17 signature (watane `identity-sign`, log 4.4). The host signs and verifies nothing for a mod: the mod that relies on a signature checks it, in its own code. Attitudes asks for the person's signature on each shared batch and verifies every batch it reads (8.4). A local statement needs no signature: attitudes records which mod stated it (F-AGT-6). | The participant's yes is the only source a reader can check. | High: every batch already signed and every reader's check. |
