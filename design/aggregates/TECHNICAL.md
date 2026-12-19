# attitudes aggregates: technical specification

How the aggregates capability realises its FUNCTIONAL: the aggregate contract and its engines. It
holds section 4 of attitudes.

## 4. The aggregate contract (L2)

Realises: F-AGG-1, F-AGG-2, F-AGG-3, F-AGG-4, F-WRK-1

```
Aggregate<In, Out>:
  name, version              // a change of arithmetic is a new version, as ComputeNet's ai:…-1 raters
  reads: kinds and subject types
  fn(attitudes: current, lens, inputs: other aggregates of the same capability) -> Out   // pure, deterministic
```

- **Batch equals incremental.** For every time t, an engine's output equals
  `fn` over the current attitudes at t. The recompute engine is `fn` itself
  and is the oracle; any other engine is tested against it on seeded
  random logs, as ComputeNet tested incremental against batch.
- **A DAG between aggregates,** inside one capability (F-AGG-4). Cycles
  exist only inside one aggregate (deliberation's argument cycles) and must
  quiesce there. No capability links another capability's crate.
- **Lenses are parameters,** never stored state: `{voices: people | agents
  | both | people-first, basis: opinion | assessment | both, weights per
  author or voice, dropped authors}`. Weights are integer per mille: 1000 is neutral, zero
  excludes, a voice weight takes precedence over an author weight. The reader's
  lens is private storage. `people-first` admits both voice types in the common
  engine and remains named in each `ResultValue.lens`; the owning capability
  applies its own precedence. The default stays `both`, and the `Lens` struct
  fields and engine signature are unchanged for copied consumers.
- **Worklists are aggregates** with output `[(subject, need, reason,
  priority)]`, with priority as integer per mille, so they obey the same
  contract and tests.

The crate API and seeded oracle are documented in `attitudes-agg/README.md`. A capability resolves subject types through C1 `get` when converting `current` records to aggregate inputs. The result carries its contributing attitude IDs and lens. A candidate engine implements `Engine` and must match `Recompute` at every prefix of a seeded state/retract log. `seeded_log` takes the consumer's own kind and subject type; consumers run `oracle` over that log and their own definitions and lenses.

The incremental engine is ComputeNet's (`../computenet-next`: signed deltas
with time and frontiers, cells, regions). These aggregates become its
stacked application: its acceptance scenarios are this contract's.

## Not designed yet

- The incremental engine (section 4): not designed yet beyond its contract; the app that needs it designs it.

## Open

- **Q1 Engine language.** Proposed: the crate is Rust (watane mods are Rust
  in wasm), and `../computenet-next`'s Python model stays the reference
  spec it is checked against. This shapes computenet-next; the human
  decides.
