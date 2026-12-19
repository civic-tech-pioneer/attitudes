# attitudes store: functional specification

The store knows the subjects, attitudes, drafts, grants, roles and claims of each space, and serves
the attitudes page: the capability every other one calls to state and read attitudes. It offers
subjects, statements, reads by kind, drafts, claims and role turns, each within the participant's
grants. Terms are those of the index.

## Requirements

### 2.1 Subjects (serves V1, V2)

- **F-SUB-1** A capability creates a subject in a space, with a type and a title.
- **F-SUB-2** Any capability can refer to a subject that another one made, and both see the same subject.
- **F-SUB-3** A subject can name other subjects (a comparison names two, an edge names its ends).

### 2.2 Attitudes (serves V1, V3)

- **F-ATT-1** An author states an attitude of a kind on a subject. It replaces that author's earlier attitude of the kind on the subject.
- **F-ATT-2** An author can retract an attitude.
- **F-ATT-3** Each attitude records its provenance: which capability, which role or page, and what it was based on (a transcript line, a comparison, another subject).
- **F-ATT-4** The participant sees every attitude in the space with its author, and can sort it by author.
- **F-ATT-5** Each attitude has a basis: opinion or assessment. A person's attitudes are opinions unless they say otherwise; an agent role states the basis its capability gives it.

### 2.3 People and agents (serves V3)

- **F-AGT-1** An agent states attitudes in its own voice, always labelled as an agent.
- **F-AGT-2** An agent can instead draft an attitude in its participant's name. It counts as the participant's only after the participant confirms it, and stays marked "agent-assisted". While a participant edits a draft value, live updates preserve the value shown in the edit box. Confirm stores those shown bytes. If that draft changes or is handled elsewhere, the page says so beside the edit and prevents a silent confirmation.
- **F-AGT-3** The participant can confirm, change or drop drafts one by one or as a list.
- **F-AGT-4** The participant can mute an agent voice in a space; its attitudes then count nowhere.
- **F-AGT-5** An agent outside the space's roles (the person's coding agent, a judge service) uses a capability through its interface, as tools, in its own voice or as drafts, with the participant's consent.

### 2.5 Worklists (serves V5)

- **F-WRK-1** Each capability gives a worklist per space: the item, what is needed, why, and how much it matters.
- **F-WRK-2** People and roles read the same worklist.
- **F-WRK-3** A taker can claim an item so others skip it; a claim lapses after a time.
- **F-WRK-4** A role only takes items the participant allowed it, within the agent layer's limits. One awaited `role-turn-detailed` returns the attitude it stated or a distinct `claim-held` result when a turn in flight holds the item's claim without taking a second claim, a distinct `session-limit` result when the agent layer's owner stored-session cap still refuses it after one cleanup and retry, or a refused, unavailable or failed result for every other cause. The existing `role-turn` remains available to compiled consumers and reports those two conditions as `refused` and `unavailable` respectively.

### 2.6 Safety (serves V2, V3)

- **F-SAF-1** A capability reads and writes only the kinds it declared, in spaces the participant granted it. A declaration gives no access; the participant sees the exact capability identity, space, and read and write kinds when approving access on the attitudes page, and can withdraw that approval. A grant applies to the immediate calling capability.
- **F-SAF-2** Everything in a local space works offline.

### 2.7 Pages (serves V7)

Every capability's page meets these; each capability adds its own in its
`FUNCTIONAL.md`.

- **F-APP-1** The page lists the participant's objects of the capability (scales, rankings, deliberations) per space, and creates, opens, renames and archives them.
- **F-APP-2** Every object opens to what is stored behind it: its subjects and every attitude, with author, voice, basis, state (stated or draft), provenance and history.
- **F-APP-3** The object's creator governs it from the page: its frame, who may add, which roles and judges run, which voices are muted.
- **F-APP-4** A person states every kind the capability defines from the page, and retracts their own.
- **F-APP-5** The page does nothing the interface cannot: whatever a person does there, another mod or an agent can do through the interface, except confirming drafts, which only the participant does.
- **F-SHW-1** The capability page starts a demo in one click: seeded subjects and the capability's agent roles, in a demo space of its own that the participant can delete. Its recorded cassette produces attitudes stamped `recorded` only while that space has no live attitude.
- **F-SHW-2** The page updates live as attitudes arrive, and animates each change of an aggregate, so a viewer sees what moved it. A link to the owner page naming `?space=<space>#drafts` opens that space with pending drafts in view when it can be loaded. A linked space that cannot be loaded falls back to the default with a plain note.
- **F-SHW-3** Every number opens to the attitudes behind it, with author, voice, basis and provenance (F-AGG-3).
- **F-SHW-4** The lens switch (people, agents, both; opinions, assessments, both) sits on every view, and switching animates the change.
- **F-SHW-9** The shared lens switch offers people first on every page that uses it and reports the selection to that page; the page names the selected lens.
- **F-SHW-5** The worklist is always visible, and a person can take an item from it in place.
- **F-SHW-6** An inside view shows the aggregates as a graph: which aggregate reads which, and the attitudes flowing in, as ComputeNet's inspector did.
- **F-SHW-7** People and agent voices look different everywhere, and the difference does not rely on color alone.
- **F-SHW-8** The pages work by keyboard and at phone width, and share one look across capabilities.

## Offer

- Each capability creates and reads subjects, states, drafts and retracts attitudes of its own kinds, and reads the kinds it may read, in spaces the participant granted it (F-SUB-1, F-ATT-1, F-ATT-2, F-SAF-1).
- Each capability claims worklist items and runs its enabled roles on them (F-WRK-3, F-WRK-4).
- Sharing reads a space's subjects and the participant's current attitudes, and the grants of the capability that asks for a share (F-SAF-1).

## Scenarios

| Scenario | Requirements |
|---|---|
| **A draft from an agent.** The extractor role reads Alice's meeting notes and drafts "Alice: support for 'ship weekly'". Alice confirms it; it becomes her attitude, marked agent-assisted. | F-AGT-2, F-AGT-3, F-ATT-3 |
