# Attitudes: functional specification

What the attitude layer does, without technology, as a whole: the capabilities it is made of, the
terms they share, and what spans them. Each capability's FUNCTIONAL holds its own requirements, with
the ids of this project (`F-<AREA>-<n>`, no prefix). Other projects cite them as attitudes
`F-<AREA>-<n>`.

## Capabilities

| Capability | Responsibility (one line) | Offers to the others | Code | Sections |
|---|---|---|---|---|
| [store](store/FUNCTIONAL.md) | knows the subjects, attitudes, drafts, grants, roles and claims of each space, and serves the attitudes page | subjects, statements, reads by kind, drafts, claims and role turns, within the participant's grants | `logic/` (except `sharing/`), `ui-src/`, `ui-kit/` | 2, 3, 5, 6, 7 |
| [aggregates](aggregates/FUNCTIONAL.md) | decides the aggregate contract, and computes aggregates and worklists from current attitudes | the contract and its recompute engine, which each capability copies | `attitudes-agg/` | 4 |
| [sharing](sharing/FUNCTIONAL.md) | shares a space between homes: signed batches, their fetch and their checks | members, refresh, pending changes and share, within the participant's grants | `logic/src/sharing/`, `ui-src/src/SharedSpaces.tsx` | 8 |

## Terms

| Term | Meaning |
|---|---|
| author | Who holds an attitude: a participant, or an agent voice. |
| agent voice | An agent that states in its own name, with the participant behind it, such as "rater (Claude) for Alice". A capability relaying a judge's assessment can distinguish judges within its own declared role; the capability claims which caller is which judge. |
| subject | What an attitude is about: an item, an option, a claim, an edge between claims, a dimension. It has a type, a title and the capability that made it. |
| attitude | One author's stance on one subject, of one kind: a credence, a rating, a preference of one subject over another. |
| kind | An attitude type a capability defines, such as `rating.score`. |
| current attitude | An author's newest attitude of a kind on a subject. Older ones are history. |
| draft | An attitude an agent proposed in its participant's name, not yet confirmed. |
| space | A set of subjects and the authors whose attitudes on them count: one participant and their agents (a local space), or a group (a shared space). |
| aggregate | A value computed from the current attitudes of a space, such as a mean rating or a claim's credence. |
| basis | Whether an attitude is an opinion (what its author thinks or prefers) or an assessment (a judgement made as a judge, of a fact or a quality). |
| judge | An agent voice whose attitudes are assessments. |
| lens | A reader's choice of whose attitudes an aggregate counts and how much: people only, agents only, both, or people first; opinions, assessments, both; minus authors the reader dropped. People first names a shared choice; each capability defines how it gives people precedence. |
| worklist | An aggregate that lists what is still needed: a subject unrated, a split rating, a crux. |
| role | An agent profile that takes items from a worklist and states or drafts attitudes for them. |

## Requirements

### 2.3 People and agents (serves V3)

- **F-AGT-6** In a local space, a mod the participant approved to write a kind (F-SAF-1) states attitudes of that kind in the participant's own voice or in an agent voice, as the mod says, and each counts at once. The approval tells the participant that the mod can do this. Attitudes records the voice and the mod that stated it, and asks for no proof that the participant acted. In a shared space, an attitude goes out as the participant's only with the participant's signature on the batch, given in the watane app (F-SHR-3).
- **F-AGT-7** In a local space, an approved mod can replace its complete agent-voice set for one first-reference subject and listed kinds in one bounded call. The replacement states new or different entries, retracts missing entries in that bound, and keeps identical entries with their ids. It commits all changes together and signals one change only when the set differs. A direct agent statement with identical value, basis and source keeps its id; retracting an absent direct agent statement succeeds without a change. Other voices, kinds and subjects are untouched (F-SAF-1).

## Scenarios

| Scenario | Requirements |
|---|---|
| **Alice and two agents rate.** Alice opens a space "Q1 backlog" with twelve items. She lets the rater role run with two profiles. Within a minute each item has two agent ratings, labelled. She rates the four she knows best. The aggregate under the lens "people and agents" puts item 7 on top; under "people only" it is item 3. She opens item 7, sees both agents rated it 8 on urgency, disagrees, and rates it 4. | F-AGT-1, F-AGG-2, F-ATT-1, F-WRK-4 |
| **Three people rate one backlog.** Alice convenes "Q1 backlog" and invites Bob and Cleo, whom she follows in watane; each follows the other two. Bob joins with the invite Alice sent him, rates in rating and shares: the watane app asks him once, and his batch is written to his folder, which he publishes beside his channel. On Alice's home Bob shows as shared, Cleo as missing. When Cleo's batch arrives, all three homes show the same aggregate and the same split, and say they used Alice's 2nd, Bob's 1st and Cleo's 1st batch. | F-SHR-1, F-SHR-2, F-SHR-3, F-SHR-4, F-SHR-6, F-SHR-7 |
