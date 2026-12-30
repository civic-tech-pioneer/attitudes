# Signed-release test runner

Build each mod folder first with `watane-dev 0.2.0 test --dir <folder>` (so it has `logic.wasm`), then pass all providers and consumers to one runner process. On Linux, this process uses Watane host v0.2.0, signs temporary releases with throwaway keys, serves the pages and calls on localhost, prints one JSON line with the port, exact installed identities and page URLs, and removes its home and keys on SIGINT or SIGTERM. `--identity local` installs those folders as `local/<slug>`; `shared` uses one publisher key; `per-mod` uses a different key for each folder. A local provider pin in a signed package is changed to the unique supplied provider's temporary key in a temporary copy. Explicit publisher pins stay exact. Supply each required provider once.

For a gate in another repository, pin this runner by commit:

```sh
RUNNER_SRC="$PWD/../.s648-runner"
git clone --no-checkout https://github.com/civic-tech-pioneer/attitudes.git "$RUNNER_SRC"
git -C "$RUNNER_SRC" fetch origin refs/pull/246/head
git -C "$RUNNER_SRC" checkout 44f5c71d80aa69f49383e3066de297c02992150a
cargo test --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
cargo build --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
"$RUNNER_SRC/runner/target/debug/attitudes-release-runner" --identity per-mod /absolute/built/provider /absolute/built/consumer
```

The measured first `cargo check` plus unit-test compile on this Linux cloud was 6m09s (2m59s and 3m10s); a cached unit test took 3–6s and a cached executable build 8s. The running host needs only localhost. Stop the process after the served assertions. This repository's `tests/s648_served.py` is an example of reading the ready line, calling pages and stopping it.
