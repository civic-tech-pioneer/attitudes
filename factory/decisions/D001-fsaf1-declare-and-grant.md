---
id: D001
date: 2026-12-01
rung: 2
trigger: door-C
door: [C]
docs: [design/FUNCTIONAL.md#2.6, design/TECHNICAL.md#3, design/TECHNICAL.md#7, watane:host/TECHNICAL.md#19.1, watane:host/TECHNICAL.md#9.2]
blind_agree: true
rounds: 1
codex: local
outcome: concluded
human: pending
---

# D001: how attitudes learns a capability's declared kinds and granted spaces (F-SAF-1)

Raised by the S236 build team (BLOCKED d51bebe6, PR #2). Steward: Deputy Rock. Counterpart: Codex (local, read-only, GPT default of the CLI).

# Frame

Question: In the attitudes mod (a watane mod that stores "attitudes" for other "capability" mods that call it through `attitudes.wit`), how does the provider know, for a given call, which kinds the calling capability declared and which spaces the participant granted it, so that it can enforce F-SAF-1?

Repository: civic-tech-pioneer/attitudes at 3601be6 (read design/VISION.md, design/FUNCTIONAL.md, design/TECHNICAL.md). Related host: civic-tech-pioneer/watane host/TECHNICAL.md (caller interface).

Clauses, verbatim:
- attitudes design/FUNCTIONAL.md 2.6: "**F-SAF-1** A capability reads and writes only the kinds it declared, in spaces the participant granted it."
- attitudes design/TECHNICAL.md 3 (table row): "| `kind` | `<capability>.<name>`, declared by the capability |"
- attitudes design/TECHNICAL.md 2 (table row): "| `origin` | the capability and space that made it |"
- attitudes design/TECHNICAL.md 1: "A watane mod cannot run another mod's code, so the engine travels as a library, not as a service."
- attitudes design/TECHNICAL.md 5: "A capability ships its roles; the participant enables each per space."
- attitudes design/TECHNICAL.md 7 (`attitudes.wit` proposal): "`subject(space, type, title, body, refs) -> id`, `get(id)`. `state(space, subject, kind, value, prov, voice)`, `draft(...)`, `retract(space, subject, kind, voice)`. `current(space, kinds, subjects?) -> list<attitude>`; `drafts(space)`. `confirm(drafts)`: shown in the attitudes page, never by the caller. `claim(space, worklist, item, ttl)`, `claims(space)`. event `changed(space, kinds)`."
- attitudes design/TECHNICAL.md top: "Interface names are proposals until the mod is adopted" (the mod is now adopted and being built).
- Initiative ledger contract C1 (watane-mods initiatives/collective-stack.md): "A capability reads and writes only the kinds it declared (F-SAF-1); the provider learns the calling mod."
- watane host/TECHNICAL.md 19.1: "`caller.identity()` is a pure read, no grant. It returns the identity of the caller of the current call, compared exactly by mods" ... "| a mod | its identity (pkg 4.1): `<publisher key>/<slug>`, or `local/<slug>` for a local mod |", "| a page | `page` |".
- Consumers named by the ledger: rating, ranking, deliberation, triage (triage "composes capabilities").

Door: C (a public interface between projects, and a security boundary of the attitudes mod). Kind: judgement.

Drivers: F-SAF-1 must hold against a capability mod that lies in its arguments (input or provenance); the provider learns the calling mod only from `caller.identity()`; C1 is public and costly to change once rating and ranking build on it; the first consumers (rating, ranking) are the next slices; a person must be able to see and withdraw what they granted (watane's vision: "each authority is explicit, minimal and visible, and the person can withdraw it").

# Blind position, Claude (written before reading Codex)

Options:
O1 Prefix rule, no manifest: a kind is declared by naming it under the caller's own slug (`<slug>.<name>`, slug from caller.identity); writes allowed only to own prefix; reads of other prefixes refused. Spaces: a grant table owned by the attitudes provider, keyed by the exact caller.identity, set only from the attitudes page by the person (like confirm); default deny except a demo space the capability itself created? No: default deny; the attitudes page asks. No WIT change beyond refusal error cases.
  + matches TECHNICAL 3 "<capability>.<name>" literally; adds no public surface; a later manifest only narrows.
  - "declared" becomes implicit: a capability can mint any name under its prefix; reads across capabilities (triage composing, rating reading ranking's kinds) impossible without a later read-declaration.
  - slug collision: two publishers with the same slug: must key by full identity, but kind strings use slug only, so kinds of `alice/rating` and `bob/rating` collide in one store.
O2 Declaration call in WIT: `declare(kinds-read, kinds-write)` per caller identity, stored by provider; first use or any widening needs the person's approval on the attitudes page; spaces granted on the same page.
  + explicit, visible, withdrawable; supports cross-capability reads (triage).
  - adds a WIT function and an approval flow now; more to build in S236.
O3 Manifest declarations read from the caller's package (watane pkg capability manifest) + provider-owned space grants bound to caller.identity (the build team's recommendation).
  + declarations ship with the signed package, cannot be widened at runtime.
  - attitudes cannot read another mod's manifest unless watane exposes it: a dependency on a watane interface that may not exist (unverified premise; must be checked in pkg/host TECHNICAL).
O4 (no document change) Postpone F-SAF-1 out of S236: build the store without enforcement until rating needs it.
  - F-SAF-1 is a functional promise and S236 outcome 1; shipping C1 without it means consumers built on an unguarded contract.

Choice: O2, with O1's prefix as the write rule inside it (a capability may declare write kinds only under its own identity's prefix; reads may name any kind and are approved by the person). Reason: the only option that is explicit and visible to the person (watane vision), supports triage's cross-capability reads, and needs no premise about watane exposing manifests. Kind strings should carry the full caller identity or a provider-assigned capability name to avoid slug collision.

# Blind position, Codex (verbatim)

My position: **the provider cannot learn declarations or space grants from `caller.identity()` alone.** It needs an authorization record bound to that identity. I would specify an attitudes-owned declaration and consent registry before rating and ranking build against C1.

I checked attitudes at `3601be6`, the local watane checkout at `31565ce1`, and the initiative ledger at `dfa65fc`.

The factual starting point matters. The host supplies the authenticated caller’s identity, “compared exactly by mods” ([watane/host/TECHNICAL.md:3072](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:3072)). It does not supply attitude declarations. `manage.mods()` requires the broad `Manage` grant, and its `mod-info` exposes host grants and links, without attitude kinds or spaces ([host/TECHNICAL.md:917–942](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:917)). There is no documented manifest-reading shortcut: WASI has “no preopened directory,” and `mod.toml` rejects unknown keys and tables ([host/TECHNICAL.md:997](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:997), [pkg/TECHNICAL.md:126](/Users/merlijn/Documents/local-projects/watane/pkg/TECHNICAL.md:126)).

**Option 1: change no document; implement a closed registry for the first consumers.**

Attitudes could ship a reviewed mapping from exact caller identities to the kinds declared in the consumers’ designs. Its own page would manage persistent space grants. Unknown identities and unlisted kinds would be denied.

For: this implements F-SAF-1 without adding C1 functions. Rating already enumerates five kinds, ranking four ([rating/design/TECHNICAL.md:32–38](/Users/merlijn/Documents/local-projects/watane-mods/rating/design/TECHNICAL.md:32), [ranking/design/TECHNICAL.md:30–35](/Users/merlijn/Documents/local-projects/watane-mods/ranking/design/TECHNICAL.md:30)). It fits P1’s constraint, “Only as far as ST1 and ST2 need” ([initiatives/collective-stack.md:48](/Users/merlijn/Documents/local-projects/watane-mods/initiatives/collective-stack.md:48)). Declaration transport is unspecified, so a curated mapping is a plausible implementation choice.

Against: attitudes releases would become coupled to consumer identities and kind changes. A different publisher’s rating implementation would need another registry entry. That sits awkwardly with the vision that “Capabilities define kinds” ([attitudes/design/VISION.md:39–41](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/VISION.md:39)). It also leaves critical security semantics implicit. I consider this defensible for a deliberately bounded first implementation, but weak as the enduring public contract.

**Option 2: attitudes owns authenticated declarations and participant grants. My choice.**

Add an explicit declaration operation to C1. Attitudes binds every declaration to the host-reported caller, never an identity argument. A declaration proposes access; it does not authorize access. The attitudes page shows the exact identity, requested kinds, operations and spaces, and records the participant’s approval. Withdrawal takes effect on subsequent operations; extending declarations does not silently extend existing approval.

For: this supplies the missing relationship between F-SAF-1 and “the provider learns the calling mod” ([FUNCTIONAL.md:61](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/FUNCTIONAL.md:61), [ledger:80](/Users/merlijn/Documents/local-projects/watane-mods/initiatives/collective-stack.md:80)). It also directly implements watane’s requirement that authority be “explicit, minimal and visible” and withdrawable ([watane/spec/VISION.md:47–49](/Users/merlijn/Documents/local-projects/watane/spec/VISION.md:47)). Role enablement alone is insufficient: “the participant enables each per space” describes roles, not every capability call ([attitudes/TECHNICAL.md:79–83](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/TECHNICAL.md:79)).

Concretely, each call must satisfy both the caller’s registered declaration and its current participant grant. Attitudes must stamp authenticated capability provenance and subject origin itself; caller-supplied `prov` remains explanatory input ([TECHNICAL.md:30,43](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/TECHNICAL.md:30)). Checks must cover indirect access too: `get(id)` resolves stored space information; `drafts(space)` cannot return undeclared kinds; batch operations check every item.

Kind identity also needs an owner bound to a full mod identity. The current `<capability>.<name>` format does **not** establish publisher uniqueness. Host identity includes the publisher, and uniqueness is per identity, not slug ([TECHNICAL.md:41](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/TECHNICAL.md:41), [host/TECHNICAL.md:612–615](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:612)). Thus two publishers can otherwise present `rating.score`. Separate kind ownership from declarations to read another capability’s kinds; cross-capability aggregate inputs are expressly required ([FUNCTIONAL.md:50](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/FUNCTIONAL.md:50)).

Against: this changes C1 and requires consent, namespace and lifecycle semantics now. Registration proves who declared something, not that it matches a package manifest. That interpretation must be explicit. C1 must also settle unauthorized metadata exposure through `changed(space,kinds)`, whose current proposal specifies no recipient filtering ([TECHNICAL.md:108–118](/Users/merlijn/Documents/local-projects/watane-mods/attitudes/design/TECHNICAL.md:108)).

**Option 3: extend watane with package-backed declarations and host-managed grants.**

For: installation could present authenticated package declarations and reuse host grant withdrawal. The host already checks current authority at every nested call ([host/TECHNICAL.md:989–993](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:989)).

Against: attitude kinds and spaces are not existing host grant types. This requires package, host and consent changes, broadening P1 beyond the ledger’s current host work ([ledger:49](/Users/merlijn/Documents/local-projects/watane-mods/initiatives/collective-stack.md:49)). I would choose it only if “declared” specifically means immutable package metadata.

The question is fairly framed as a security-contract gap, but it slightly conflates identification with authorization discovery. Also, “cannot run another mod’s code” concerns the aggregate-library design; typed calls plainly exist. Finally, triage → rating → attitudes identifies **rating** at attitudes ([host/TECHNICAL.md:1047–1053](/Users/merlijn/Documents/local-projects/watane/host/TECHNICAL.md:1047)). F-SAF-1 therefore governs the immediate caller; upstream delegation needs an explicit policy at the composing capability boundary.
# The tree

Q  How does the attitudes provider know, per call, which kinds the calling capability declared and which spaces the participant granted it (F-SAF-1)?
   drivers: F-SAF-1 against a lying caller; provider learns only caller.identity (host 19.1); C1 public, costly to change; watane VISION "explicit, minimal and visible ... withdraw"; first consumers rating and ranking next.

O1 Closed or implicit declarations, no C1 change. Variants: (a) prefix rule: a capability writes only kinds under its own name, reads others refused [claude]; (b) a reviewed registry inside attitudes mapping exact caller identities to their kinds [codex]. Spaces: participant grants on the attitudes page, keyed by exact caller.identity.  changes: attitudes TECHNICAL 3/7 wording  door: C  undo: add a declare call later (consumers then migrate)
   + no new C1 surface; fits P1's "only as far as ST1 and ST2 need" [codex, ledger:48, diagnostic: yes]
   + (a) matches TECHNICAL 3 "<capability>.<name>" literally [claude, diagnostic: no]
   - (a) "declared" becomes implicit; cross-capability reads impossible though FUNCTIONAL 50 needs aggregate inputs across capabilities [claude+codex, diagnostic: yes]
   - (b) couples attitudes releases to consumer identities; contradicts VISION 39-41 "Capabilities define kinds" [codex, diagnostic: yes]
   - slug in kind string collides across publishers (host 612-615) [claude+codex, diagnostic: no (applies to all options unless fixed)]
O2 Explicit declaration operation in C1, bound to host caller.identity (never an argument); a declaration proposes, the participant approves on the attitudes page (identity, kinds, read/write, spaces), withdrawable; widening needs new approval. Provider stamps origin/prov capability itself; checks get/drafts/batches and filters changed(space,kinds). Kind ownership bound to full identity; read-declarations of other capabilities' kinds allowed with approval.  changes: attitudes TECHNICAL 3, 7 (C1 WIT), FUNCTIONAL F-SAF-1 note  door: C  undo: costly once consumers call declare
   + only option that is explicit, visible, withdrawable (watane VISION 47-49) [claude+codex, diagnostic: yes]
   + supports cross-capability reads (FUNCTIONAL 50, triage) [claude+codex, diagnostic: yes]
   + no unverified premise about watane exposing manifests (host 917-942, 997; pkg 126) [codex, diagnostic: yes]
   - adds C1 surface and a consent flow now, more to build in S236 [claude+codex, diagnostic: yes]
   - registration proves who declared, not that it matches a package manifest [codex, diagnostic: no]
   - must settle changed() metadata exposure and delegation (triage->rating->attitudes sees rating) [codex, diagnostic: no]
O3 watane package-backed declarations and host-managed grants (the build team's recommendation).  changes: watane pkg, host, consent; attitudes TECHNICAL  door: C (cross-project)  undo: costly, two projects
   + declarations ship immutable with the signed package; host withdrawal reused (host 989-993) [codex, diagnostic: yes]
   - attitude kinds and spaces are not host grant types; widens P1 beyond the ledger's host work (ledger:49) [codex, diagnostic: yes]
   - mod.toml rejects unknown keys; no manifest read path today (pkg 126, host 997) [codex, diagnostic: yes]
O4 Postpone F-SAF-1 out of S236 (no document change).  - consumers build on an unguarded contract; S236 outcome 1 names it [claude, diagnostic: yes]

Positions: blind: claude O2, codex O2; r1: claude O2, codex O2 (no change); r2: not run (choices agree).

# Round 1, Claude
Strongest case for O1(b), not chosen: P1 has exactly two named consumers with fixed kind lists (rating 5, ranking 4). A closed registry delivers F-SAF-1 today with zero public surface; when a third publisher appears, a declare call is additive, and only new consumers would use it. Nothing in C1 is then promised that might be wrong.
Strongest objection to O2: it fixes a consent flow and a declare signature into a public WIT before any consumer has used it; if its shape is wrong (per-space vs global approval, read vs write granularity), every consumer migrates. And the attitudes page approval adds a UI task to an already split slice.
Choice again: O2. O1(b) puts the authority in attitudes' release, not in the person's hands, which is against watane VISION 47-49 and attitudes VISION 39-41; and "additive later" is not free: consumers built against an implicit registry would never call declare, so the later migration is the same cost. Keep O2's WIT minimal: one `declare(reads: list<kind>, writes: list<kind>)`; approval per space on the attitudes page; refusals as error cases.

# Round 1, Codex (verbatim)

I remain with O2, but the strongest alternative is O3. Its appeal is architectural: declarations and grants would share the lifecycle of the installed code whose authority they constrain. O2 can enforce a sound boundary, but it makes attitudes responsible for another authority system, with its own approval, withdrawal, update and composition rules.

The strongest case for O3 is that “declared” should mean something inspectable before execution. A package-backed declaration lets the participant examine a capability’s requested kinds alongside its identity and version. An update that widens access produces a visible permission change. Runtime registration instead lets code manufacture its declaration after installation. Participant approval can constrain that request, but the connection between installed software, its advertised needs and its effective authority becomes a convention maintained by attitudes.

O3 also puts withdrawal where the participant already manages mod authority. The host already checks current grants during execution rather than treating an earlier approval as permanently sufficient. Extending that machinery could give attitudes access the same lifecycle guarantees. The person would have one place to inspect and withdraw authority, rather than having to remember that removing a host grant and removing an attitudes grant are separate operations.

This need not require the host to understand ratings or deliberation. A possible design would support provider-defined permissions while leaving their meaning with attitudes. That is additional design work, not an existing facility, but it weakens the objection that O3 necessarily turns domain concepts into host concepts. With several consumers approaching a costly public contract, paying that infrastructure cost once could be cheaper than migrating them later. O3’s strongest argument is therefore consistency across installation, updates, consent and withdrawal—not that signatures make a capability’s claims trustworthy.

My strongest objection to O2 is that the option currently promises more than its specified mechanism establishes. Authenticating a declaration and checking ordinary reads and writes does not finish this security boundary. Existing operations expose data through identifiers, batches, claims and notifications, while composition introduces calls made under another capability’s identity. Unless those paths have explicit semantics, O2 risks looking complete because it has a consent page.

The notification problem is concrete. Host TECHNICAL §9.2 says that the emitter never learns its subscribers and that subscribers receive the same event values. Attitudes therefore cannot simply “filter changed(space, kinds)” separately for each subscriber using the proposed outlet. Checking subscription requests inside attitudes would not change the host’s delivery rules. Broadcasting first and asking recipients to discard unauthorized kinds already exposes the metadata. O2 must change that part of C1, use authorized polling, or specify an authenticated recipient-bound channel. This is substantive interface work before rating and ranking depend on it.

Composition exposes a second limit. In triage → rating → attitudes, attitudes sees rating. A grant to rating does not tell attitudes whether the participant also intended triage to obtain the resulting data or trigger that write. A caller-supplied upstream identity cannot repair this. O2 must define its grants as authority for the immediate capability and require rating to police its own callers. If the intended guarantee instead follows the originating app through the chain, O2 is insufficient under the stated identity constraint; authenticated host support becomes necessary.

I nevertheless choose O2 because F-SAF-1, as framed, can be enforced for the immediate calling capability without first introducing a cross-project permission framework. The decisive distinction is between a declaration and authority: an authenticated capability may propose access, but its proposal grants nothing.

For each call, attitudes should obtain the exact host identity and look up its own persisted declaration and participant approvals. Effective access is the intersection of that caller’s declared kinds, the approved read or write operations, and the approved space. Missing entries deny access. Widening a declaration cannot widen an existing approval; withdrawal removes effective authority for subsequent operations. Ownership of a kind must resolve to a full publisher-and-slug identity, with short names serving only as presentation.

Cross-capability reads remain possible through explicit read declarations and approval. Subject access needs space checks even where no attitude kind appears in the signature. Identifier reads must resolve the stored object’s space and check access; drafts, claims and batches need equally explicit rules. Attitudes stamps the authenticated capability and actual space into provenance and origin. Supplied provenance remains descriptive data and cannot establish authority.

Before consumers adopt C1, I would make those semantics—including denial behavior, withdrawal, immediate-caller scope and a feasible notification mechanism—part of the contract. Declaration and approval must remain separate, with approval restricted to the participant-facing path.

My choice has not changed. O3’s lifecycle argument is strong, and the tree overstates O2’s uniqueness: explicit, visible, withdrawable grants are possible under other options too. O2 wins here because it can establish the required boundary with today’s authenticated caller identity, provided its remaining contract decisions are settled now.
# New argument in round 1 (Codex), added to the tree
O2 - per-subscriber filtering of `changed(space, kinds)` is impossible: host 9.2 sends every subscriber "the same function name, the same values", and the emitter never learns its subscribers [codex, host/TECHNICAL.md 9.2 item 5, diagnostic: no (every option that keeps the event as proposed leaks it)]. Rebutted by the conclusion below: the event carries no space and no kind.
O2 - composition: triage -> rating -> attitudes identifies rating only (host 19.1) [codex, diagnostic: no]. Accepted cost for both: a grant is authority for the immediate caller; a composing capability polices its own callers.

# The six conditions
1. Same option at the end: yes (O2, blind and round 1).
2. Every change of choice names its argument: yes (no change).
3. Diagnostic cons against O2: "adds C1 surface and a consent flow now" is an accepted cost for both (Claude r1, Codex r1). The notification con is rebutted by the event change below. None open.
4. Keeps every VISION clause, no Door H: yes. It narrows authority (watane VISION "explicit, minimal and visible ... withdraw"), weakens no check, deletes nothing.
5. Deciding factual premises backed by the repository: yes. No manifest read path for another mod (watane host/TECHNICAL.md 6.5 "no preopened directory"; pkg/TECHNICAL.md 4.2 "Unknown keys and tables are refused"; manage.mods needs Manage, host 917-942); events carry the same values to every subscriber (host 9.2 item 5); caller identity is `<publisher key>/<slug>` (host 19.1). Checked by the steward at watane 31565ce1.
6. Each option steelmanned by a side that did not choose it: O1 by Claude (r1), O3 by Codex (r1). O4 (postpone F-SAF-1) is dropped as not viable rather than steelmanned: F-SAF-1 is a FUNCTIONAL contract and S236 outcome 1 names it.

# Outcome: concluded, O2

- C1 gains one declaration call bound to `caller.identity()` (never an identity argument): the kinds a capability reads and the kinds it writes. A declaration proposes; it grants nothing.
- The participant approves, per space, on the attitudes page (the path of `confirm`, never the caller): the exact caller identity, read and write kinds, the space. Effective access = declared ∩ approved ∩ space; anything missing is refused. Widening a declaration never widens an approval; withdrawal applies to the next call.
- A kind is owned by the full identity that declared it for writing; `<capability>.<name>` is its presentation. Two publishers' `rating.score` are two kinds.
- attitudes stamps the authenticated caller and the actual space into `origin` and `prov`; caller-supplied `prov` explains, never authorizes. `get(id)`, `drafts`, `claims` and every batch item are checked against the stored object's space and kind.
- The event `changed` carries no space and no kind (host 9.2 gives every subscriber the same values); a subscriber re-reads through checked calls.
- A grant is authority for the immediate caller; a composing capability polices its own callers.
- Spec edits: the S236 build team writes these into attitudes design/TECHNICAL.md 3 and 7 and the F-SAF-1 line's note with the spec-change skill. Undo: costly once rating and ranking call `declare`; cheap until S236 merges.
