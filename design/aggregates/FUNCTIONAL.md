# attitudes aggregates: functional specification

The aggregates capability decides the aggregate contract: an aggregate is a deterministic function of
the current attitudes it reads, through a lens, and worklists are aggregates too. Each capability
computes its own aggregates under this contract. Terms are those of the index.

## Requirements

### 2.4 Aggregates and lenses (serves V2, V3, V4, V6)

- **F-AGG-1** An aggregate gives the same value on every home that holds the same attitudes.
- **F-AGG-2** Every aggregate can be read through a lens, and shows which lens it used.
- **F-AGG-5** A reader can choose a named people-first lens. Every aggregate reports that name in its result. The capability that owns the aggregate defines how people take precedence; the shared engine includes both people and agent voices.
- **F-AGG-3** Every aggregate can show the attitudes it came from.
- **F-AGG-4** An aggregate reads only its own capability's kinds and aggregates. A value from another capability enters only as an attitude that an app states, with the source named in its provenance.

## Offer

- Each capability computes its aggregates and its worklist from current attitudes it read, under the same contract, and gets the same value on every home (F-AGG-1, F-WRK-1).

## Scenarios

| Scenario | Requirements |
|---|---|
| Alice and two agents rate (in the index): the same attitudes under two lenses give two orders, each showing the attitudes behind it. | F-AGG-2, F-AGG-3 |
