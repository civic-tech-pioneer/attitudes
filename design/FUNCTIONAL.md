# Attitudes: functional

What the attitude layer does, without technology. `VISION.md` says why,
`TECHNICAL.md` how.

## 1. Terms

| Term | Meaning |
|---|---|
| author | Who holds an attitude: a participant, or an agent voice. |
| agent voice | An agent that states in its own name, with the participant behind it, such as "rater (Claude) for Alice". |
| subject | What an attitude is about: an item, an option, a claim, an edge between claims, a dimension. It has a type, a title and the capability that made it. |
| attitude | One author's stance on one subject, of one kind: a credence, a rating, a preference of one subject over another. |
| kind | An attitude type a capability defines, such as `rating.score`. |
| current attitude | An author's newest attitude of a kind on a subject. Older ones are history. |
| draft | An attitude an agent proposed in its participant's name, not yet confirmed. |
| space | A set of subjects and the authors whose attitudes on them count: one participant and their agents (stage 2), or a group (stage 5). |
| aggregate | A value computed from the current attitudes of a space, such as a mean rating or a claim's credence. |
| basis | Whether an attitude is an opinion (what its author thinks or prefers) or an assessment (a judgement made as a judge, of a fact or a quality). |
| judge | An agent voice whose attitudes are assessments. |
| lens | A reader's choice of whose attitudes an aggregate counts and how much: people only, agents only, both; opinions, assessments, both; minus authors the reader dropped. |
| worklist | An aggregate that lists what is still needed: a subject unrated, a split rating, a crux. |
| role | An agent profile that takes items from a worklist and states or drafts attitudes for them. |
| shared space | A space shared by members, each on their own watane home (stage 5). |
| member | A person in a shared space, named by their public key. |
| convener | The member who made a shared space and invites the others. |
| batch | One member's current attitudes in a shared space, signed by the member, shared at once. |
| missing member | A member of whom no batch has arrived yet. |
| silent member | A member whose last batch still counts, but whose newest could not be fetched or checked just now. |

## 2. Requirements

### 2.1 Subjects

- **F-SUB-1** A capability creates a subject in a space, with a type and a title.
- **F-SUB-2** Any capability can refer to a subject that another one made, and both see the same subject.
- **F-SUB-3** A subject can name other subjects (a comparison names two, an edge names its ends).

### 2.2 Attitudes

- **F-ATT-1** An author states an attitude of a kind on a subject. It replaces that author's earlier attitude of the kind on the subject.
- **F-ATT-2** An author can retract an attitude.
- **F-ATT-3** Each attitude records its provenance: which capability, which role or page, and what it was based on (a transcript line, a comparison, another subject).
- **F-ATT-4** The participant sees every attitude in the space with its author, and can sort it by author.
- **F-ATT-5** Each attitude has a basis: opinion or assessment. A person's attitudes are opinions unless they say otherwise; an agent role states the basis its capability gives it.

### 2.3 People and agents

- **F-AGT-1** An agent states attitudes in its own voice, always labelled as an agent.
- **F-AGT-2** An agent can instead draft an attitude in its participant's name. It counts as the participant's only after the participant confirms it, and stays marked "agent-assisted". While a participant edits a draft value, live updates preserve the value shown in the edit box. Confirm stores those shown bytes. If that draft changes or is handled elsewhere, the page says so beside the edit and prevents a silent confirmation.
- **F-AGT-3** The participant can confirm, change or drop drafts one by one or as a list.
- **F-AGT-4** The participant can mute an agent voice in a space; its attitudes then count nowhere.
- **F-AGT-5** An agent outside the space's roles (the person's coding agent, a judge service) uses a capability through its interface, as tools, in its own voice or as drafts, with the participant's consent.
- **F-AGT-6** A mod states an attitude in the participant's own voice only when the source it names is guaranteed to be the participant (TECHNICAL Q6: the interaction signature from where the participant acts). In a shared space, that is the participant's signature on the batch, given in the watane app (F-SHR-3). Elsewhere, other mods state in their own agent voice or draft for the participant.

### 2.4 Aggregates and lenses

- **F-AGG-1** An aggregate gives the same value on every home that holds the same attitudes.
- **F-AGG-2** Every aggregate can be read through a lens, and shows which lens it used.
- **F-AGG-3** Every aggregate can show the attitudes it came from.
- **F-AGG-4** An aggregate reads only its own capability's kinds and aggregates. A value from another capability enters only as an attitude that an app states, with the source named in its provenance.

### 2.5 Worklists

- **F-WRK-1** Each capability gives a worklist per space: the item, what is needed, why, and how much it matters.
- **F-WRK-2** People and roles read the same worklist.
- **F-WRK-3** A taker can claim an item so others skip it; a claim lapses after a time.
- **F-WRK-4** A role only takes items the participant allowed it, within the agent layer's limits. One awaited `role-turn-detailed` returns the attitude it stated or a distinct `claim-held` result when a turn in flight holds the item's claim without taking a second claim, a distinct `session-limit` result when the agent layer's owner stored-session cap still refuses it after one cleanup and retry, or a refused, unavailable or failed result for every other cause. The existing `role-turn` remains available to compiled consumers and reports those two conditions as `refused` and `unavailable` respectively.

### 2.6 Safety

- **F-SAF-1** A capability reads and writes only the kinds it declared, in spaces the participant granted it. A declaration gives no access; the participant sees the exact capability identity, space, and read and write kinds when approving access on the attitudes page, and can withdraw that approval. A grant applies to the immediate calling capability.
- **F-SAF-2** Everything works offline in stages 2 to 4.
- **F-SAF-3** A shared space is public until watane has private channels: anyone who knows a member's location and the space reads that member's batches. The participant is told so before their first share.

### 2.8 Sharing (stage 5)

- **F-SHR-1** A convener makes a shared space with a title and invites people they follow; the invite is a short text the convener hands over. The convener can invite more people later.
- **F-SHR-2** A person joins with an invite from a convener they follow, if the convener invited them; joining signs nothing.
- **F-SHR-3** A member shares: their current attitudes in the space, in their own voice, go out as one batch after one confirmation in the watane app. Nothing is shared without it, and a refusal changes nothing. Agent voices in a shared space wait for TECHNICAL Q2: an agent drafts there, and only what the participant confirms is shared.
- **F-SHR-4** A member's batch is written as a file that the member publishes on their own web host, beside their channel.
- **F-SHR-5** A home fetches each member's newest batch from that member's location, and accepts it only when its author is a member this home follows, it is signed by that member's followed key, belongs to this space, and is newer than the one it holds. A batch can also be handed in as a file, with the same checks.
- **F-SHR-6** A member's current attitudes in a shared space are those of their newest accepted batch. Every home that holds the same batches, byte for byte, and excludes the same members shows the same aggregates, and says which batch of each member it used.
- **F-SHR-7** Each member is shown as shared (with when this home received their newest batch), missing, silent or excluded, with the reason in plain words.
- **F-SHR-8** A capability reads a shared space's members and their current attitudes through the attitudes interface, hears when a new batch arrives, and asks for a share in one confirmation, within its grants (F-SAF-1): it reads only the kinds it may read, and its share sends only changes of the kinds it may write, never another capability's pending changes.
- **F-SHR-9** Subjects travel with the batch of the member who made them, so a member who joins later sees the scale and its entries.
- **F-SHR-10** A member's batch is never changed by anyone else: a forged, altered, replayed, older or other-space batch, or one that names another member as its author, is refused and shown as the reason.

Removal of a shared space, including clearing a sticky exclusion, comes after stage 5.

### 2.7 Pages

Every capability's page meets these; each capability adds its own in its
`FUNCTIONAL.md`.

- **F-APP-1** The page lists the participant's objects of the capability (scales, rankings, deliberations) per space, and creates, opens, renames and archives them.
- **F-APP-2** Every object opens to what is stored behind it: its subjects and every attitude, with author, voice, basis, state (stated or draft), provenance and history.
- **F-APP-3** The object's creator governs it from the page: its frame, who may add, which roles and judges run, which voices are muted.
- **F-APP-4** A person states every kind the capability defines from the page, and retracts their own.
- **F-APP-5** The page does nothing the interface cannot: whatever a person does there, another mod or an agent can do through the interface, except confirming drafts, which only the participant does.
- **F-SHW-1** The capability page starts a demo in one click: seeded subjects and the capability's agent roles, in a demo space of its own that the participant can delete. Its recorded cassette produces attitudes stamped `recorded` only while that space has no live attitude (TECHNICAL 6, Demo seed).
- **F-SHW-2** The page updates live as attitudes arrive, and animates each change of an aggregate, so a viewer sees what moved it. A link to the owner page naming `?space=<space>#drafts` opens that space with pending drafts in view when it can be loaded. A linked space that cannot be loaded falls back to the default with a plain note.
- **F-SHW-3** Every number opens to the attitudes behind it, with author, voice, basis and provenance (F-AGG-3).
- **F-SHW-4** The lens switch (people, agents, both; opinions, assessments, both) sits on every view, and switching animates the change.
- **F-SHW-5** The worklist is always visible, and a person can take an item from it in place.
- **F-SHW-6** An inside view shows the aggregates as a graph: which aggregate reads which, and the attitudes flowing in, as ComputeNet's inspector did.
- **F-SHW-7** People and agent voices look different everywhere, and the difference does not rely on color alone.
- **F-SHW-8** The pages work by keyboard and at phone width, and share one look across capabilities.

## 3. Journeys

**Alice and two agents rate.** Alice opens a space "Q1 backlog" with twelve
items. She lets the rater role run with two profiles. Within a minute each
item has two agent ratings, labelled. She rates the four she knows best.
The aggregate under the lens "people and agents" puts item 7 on top; under
"people only" it is item 3. She opens item 7, sees both agents rated it 8
on urgency, disagrees, and rates it 4.

**Three people rate one backlog.** Alice convenes "Q1 backlog" and
invites Bob and Cleo, whom she follows in watane; each follows the other
two. Bob joins with the invite Alice sent him, rates in rating and shares:
the watane app asks him once, and his batch is written to his folder,
which he publishes beside his channel. On Alice's home Bob shows as shared,
Cleo as missing. When Cleo's batch arrives, all three homes show the same
aggregate and the same split, and say they used Alice's 2nd, Bob's 1st and
Cleo's 1st batch.

**A draft from an agent.** The extractor role reads Alice's meeting notes and
drafts "Alice: support for 'ship weekly'". Alice confirms it; it becomes her
attitude, marked agent-assisted.
