# attitudes aggregates: vision

The aggregates capability is the one place that decides what an aggregate is, a deterministic
function of the current attitudes it reads through a lens, and computes it with the engine every
other engine is checked against.

## Why

Two homes with the same attitudes must show the same numbers, and a faster engine must never change
them. One contract, with its recompute engine as the oracle, lets every capability compute its own
aggregates and lets a later engine replace the first one without anyone noticing.

## Role

Service provider: the contract and its engine.

## Goals served

| Goal | How aggregates serves it |
|---|---|
| V3 People and agents | A lens chooses whose attitudes count, per read. |
| V4 Aggregates anyone can check | Every aggregate is a pure function of the attitudes it reads. |
| V5 Work is visible | A worklist is an aggregate under the same contract. |
| V6 Engine behind a contract | The recompute engine is the oracle any other engine is checked against. |

## Responsibilities

- decides the aggregate contract: what an aggregate reads, and that it is pure and deterministic;
- does the recompute engine, the oracle every other engine must match;
- decides what a lens may change about a read: whose attitudes count, and how much;
- decides that a worklist is an aggregate, under the same contract.

## Secrets

How an engine computes: whether it recomputes or updates.

## Never

- **VB9** Never stores an attitude: the store does.
- **VB10** Never reads another capability's kinds or aggregates: a higher-level capability or app does, and states the value as an attitude (project VB5).

## Collaborators

Relied on by every capability mod, which runs its engine over that mod's own aggregates. Relies on
the store through those mods, which read the current attitudes an aggregate sees.

## Success

- Two homes that hold the same attitudes compute the same value, to the last digit.
- A faster engine shows the same numbers as the recompute engine on the same attitudes.
