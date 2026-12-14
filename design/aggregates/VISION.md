# attitudes aggregates: vision

The aggregates capability is the one place that decides what an aggregate is: a deterministic
function of the current attitudes it reads, through a lens.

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
- knows a lens as a parameter of a read, never as stored state;
- decides that a worklist is an aggregate, under the same contract and tests.

## Secrets

How an engine computes: whether it recomputes or updates.

## Never

- **VB9** Never stores an attitude: the store does.
- **VB10** Never reads another capability's kinds or aggregates: an app or a higher-level capability carries a value across as an attitude it states.

## Collaborators

Relied on by every capability, which computes its own aggregates under the contract. Relies on no
other capability.

## Success

- Two homes that hold the same attitudes compute the same value, to the last digit.
- A candidate engine matches the recompute engine at every prefix of a seeded log.
