# attitudes-agg

`attitudes-agg` implements the L2 contract in [design/TECHNICAL.md](../design/TECHNICAL.md#4-the-aggregate-contract-l2). A capability defines named, versioned `Aggregate`s with owned attitude kinds, subject types, dependencies, and a pure compute function. `Definition::new` refuses missing dependencies, duplicate names and cycles. `Recompute` evaluates in dependency order. Its result carries the version, lens, output and contributing attitude IDs. Worklists are `Output::Worklist` with subject, need, reason and priority.

The capability fetches `current` from C1 and resolves each subject's type through `get` before constructing `Attitude` inputs. Use only its own declared kinds; the provider enforces the read grant. `Lens` is passed to each evaluation. The compute function can use `lens.weight(attitude)` for weighted arithmetic. Weights are integer per mille: 1000 is neutral, zero excludes, and a voice weight wins over the author weight. Worklist priority is also integer per mille. A dropped or excluded attitude gets `None`. `Selection::PeopleFirst` is a named choice carried unchanged in each result. The common engine includes both voice types for it; the owning capability decides precedence. `Lens::default()` remains `Both`, and consumers at existing source-copy pins keep their behavior.

An engine implements `Engine::evaluate`. `oracle(&engine, &definition, &log, &lens)` compares its output to `Recompute` after every prefix, including the empty log. `seeded_log(seed, length, kind, subject_type)` creates reproducible state and retract sequences. Consumers should test their engine with multiple seeds and lenses. The crate's unit tests run in CI through `check.sh`.

## Watane consumers

Watane's mod build admits only allowlisted crates. To use the aggregate engine:

1. Copy the library source from a pinned attitudes commit with `python3 scripts/copy-agg.py <commit> <consumer-mod>`. Pin a commit reachable from `main`; the script records its full ID and the source blob in the copy.
2. Run the same command with `--check --blob <source-blob-id>` in CI. Use a full-history checkout of `../attitudes`. The blob fallback serves this repository's pre-merge pin while the source blob remains in the squash-merged tree; it checks content but treats the header commit as provenance text.
3. If the mod does not call every exported API, mark `mod attitudes_agg;` with `#[expect(dead_code, reason = "the verbatim source includes oracle APIs not used by this mod")]`.
4. List `serde_json` in the consumer's `logic/Cargo.toml`.

Do not edit the copy directly; update the origin commit and regenerate. `tests/fixtures/aggregate` is the live example. An engine candidate runs `oracle` over seeded logs with the copied module, or in native crate tests before distribution.
