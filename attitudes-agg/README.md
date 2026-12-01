# attitudes-agg

`attitudes-agg` implements the L2 contract in [design/TECHNICAL.md](../design/TECHNICAL.md#4-the-aggregate-contract-l2). A capability defines named, versioned `Aggregate`s with owned attitude kinds, subject types, dependencies, and a pure compute function. `Definition::new` refuses missing dependencies, duplicate names and cycles. `Recompute` evaluates in dependency order. Its result carries the version, lens, output and contributing attitude IDs. Worklists are `Output::Worklist` with subject, need, reason and priority.

The capability fetches `current` from C1 and resolves each subject's type through `get` before constructing `Attitude` inputs. Use only its own declared kinds; the provider enforces the read grant. `Lens` is passed to each evaluation. The compute function can use `lens.weight(attitude)` for weighted arithmetic. A dropped or excluded attitude gets `None`.

An engine implements `Engine::evaluate`. `oracle(&engine, &definition, &log, &lens)` compares its output to `Recompute` after every prefix, including the empty log. `seeded_log(seed, length, kind)` creates reproducible state and retract sequences. Consumers should test their engine with multiple seeds and lenses. The crate's unit tests run in CI through `check.sh`.

## Watane consumers

Watane's mod build admits only allowlisted crates. Copy the library source from a pinned attitudes commit into a mod with `python3 scripts/copy-agg.py <commit> <consumer-mod>`, then run the same command with `--check` in CI. The copy has a comment naming the full origin commit. The consumer lists `serde_json` in `logic/Cargo.toml` and declares `mod attitudes_agg;` in its logic root. Do not edit the copy directly; update the origin commit and regenerate. `tests/fixtures/aggregate` is the live example. An engine candidate runs `oracle` over seeded logs with the copied module, or in native crate tests before distribution.
