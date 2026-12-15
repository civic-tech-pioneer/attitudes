# attitudes sharing: vision

Sharing is the one place that carries a space's attitudes between homes: who belongs to each shared
space, each member's signed batch, and the checks a home runs before it counts one.

## Why

Several people, each on their own home, read one aggregate over all their attitudes. That needs each
member's attitudes to travel, signed by the person, and every home to accept only what the member
signed, so the homes agree without a server.

## Role

Interfacer between homes; controller of which batches count.

## Goals served

| Goal | How sharing serves it |
|---|---|
| V3 People and agents | The person approves each batch before it is signed, so the source a shared attitude names is the person. |
| V4 Aggregates anyone can check | Every home that holds the same batches shows the same aggregates. |

## Responsibilities

- knows the shared spaces of this home, their convener, members and rosters;
- does a share: assembles the member's current attitudes as one batch and has it signed after the person's yes;
- does the fetch of each member's newest batch from where the person follows that member;
- decides whether a batch counts: its form, author, signature, space and order;
- knows each member's state, and the reason for it.

## Secrets

The batch form and where a batch is kept; how a home fetches it.

## Never

- **VB11** Never signs a batch: the watane app does, after the person's yes.
- **VB12** Never holds an unconfirmed draft for sharing: the store does, until the participant confirms it.
- **VB13** Never changes another member's batch: that member's own home does, when the member shares (project VB2).

## Collaborators

Relies on the store (subjects, current attitudes and grants) and on watane (signing, trusted peers,
storage, fetching). Relied on by the store (accepted batches) and by capabilities that read or share a shared space.

## Success

- Every home that holds the same batches shows the same aggregates, and says which batch of each member it used.
- A forged, altered, replayed, older or other-space batch is refused, and the member shows the reason.
