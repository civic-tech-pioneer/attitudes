# attitudes sharing: functional specification

Sharing shares a space between homes: each member's current attitudes travel as one signed batch, and
every home that holds the same batches shows the same aggregates. It offers the other capabilities a
shared space's members, a refresh, the pending changes of their kinds and a share, within their
grants.

## Terms

| Term | Meaning |
|---|---|
| shared space | A space shared by members, each on their own watane home. |
| member | A person in a shared space, named by their public key. |
| convener | The member who made a shared space and invites the others. |
| batch | One member's current attitudes in a shared space, signed by the member, shared at once. |
| missing member | A member of whom no batch has arrived yet. |
| silent member | A member whose last batch still counts, but whose newest could not be fetched or checked just now. |

## Requirements

### 2.8 Sharing (serves A3, A4)

- **F-SHR-1** A convener makes a shared space with a title and invites people they follow; the invite is a short text the convener hands over. The convener can invite more people later.
- **F-SHR-2** A person joins with an invite from a convener they follow, if the convener invited them; joining signs nothing.
- **F-SHR-3** A member shares: their current attitudes in the space, in their own voice, go out as one batch after one confirmation in the watane app. Nothing is shared without it, and a refusal changes nothing. Agent voices do not travel in a shared space (open: Q2): an agent drafts there, and only what the participant confirms is shared.
- **F-SHR-4** A member's batch is written as a file that the member publishes on their own web host, beside their channel.
- **F-SHR-5** A home fetches each member's newest batch from that member's location, and accepts it only when its author is a member this home follows, it is signed by that member's followed key, belongs to this space, and is newer than the one it holds. A batch can also be handed in as a file, with the same checks.
- **F-SHR-6** A member's current attitudes in a shared space are those of their newest accepted batch. Every home that holds the same batches, byte for byte, and excludes the same members shows the same aggregates, and says which batch of each member it used.
- **F-SHR-7** Each member is shown as shared (with when this home received their newest batch), missing, silent or excluded, with the reason in plain words.
- **F-SHR-8** A capability reads a shared space's members and their current attitudes through the attitudes interface, hears when a new batch arrives, and asks for a share in one confirmation, within its grants (F-SAF-1): it reads only the kinds it may read, and its share sends only changes of the kinds it may write, never another capability's pending changes.
- **F-SHR-9** Subjects travel with the batch of the member who made them, so a member who joins later sees the scale and its entries.
- **F-SHR-10** A member's batch is never changed by anyone else: a forged, altered, replayed, older or other-space batch, or one that names another member as its author, is refused and shown as the reason.
- **F-SAF-3** A shared space is public until watane has private channels: anyone who knows a member's location and the space reads that member's batches. The participant is told so before their first share.

## Offer

- A capability reads a shared space's members and their current attitudes, hears when a new batch arrives, and asks for a share in one confirmation, within its grants (F-SHR-8).

## Scenarios

| Scenario | Requirements |
|---|---|
| Three people rate one backlog (in the index). | F-SHR-1, F-SHR-2, F-SHR-3, F-SHR-4, F-SHR-6, F-SHR-7 |

## Later

- Removal of a shared space, including clearing a sticky exclusion.
