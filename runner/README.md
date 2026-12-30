# Signed-release test runner

Build every mod folder first with `watane-dev test --dir <folder>` (watane-dev 0.2.0). Supply the built provider folders as well as consumers. For this repository, `tests/role_mock.py --prepare <scratch-dir>` builds the `agent` provider; `watane-dev test --dir .` builds attitudes, and `watane-dev test --dir tests/fixtures/s648/consumer` builds the probe. `logic.wasm` is ignored by git, so a fresh clone needs these build steps.

The runner uses Watane host v0.2.0. `--identity local` installs folders as `local/<slug>`. `shared` signs all releases with one publisher key. `per-mod` signs each mod with its own key, as publish would. Null dependency pins become the publishing key in both signed modes. A cross-publisher null pin therefore leaves the provider missing. `--pick-providers` explicitly binds each missing provider to the one supplied mod of that slug, through the host's plan, and prints each consumer, pin and selected identity on stderr. Explicit publisher pins stay exact. Supply each required provider once if using `--pick-providers`.

`--home <dir>` keeps host state and signing keys across stops. Publisher folders are named by slug (with a numeric suffix if that slug is supplied twice), so another build of the same mod keeps its identity. The ready line reports `new`, `update` or `unchanged` for each mod. A newer build under the same `local/<slug>` reads its earlier state; changing from local to a publisher identity is a separate install, not an upgrade. Without `--home`, the home is under `TMPDIR` and is removed on SIGINT, SIGTERM and startup errors. SIGKILL relies on the OS to clear `TMPDIR`.

For a gate in another repository, pin a commit **on main** that contains `runner/`. After this PR merges, the deputy will provide its merged SHA. Fetch that SHA directly; do not pin a moving PR ref. The following commands can run again with the same checkout and Cargo cache:

```sh
RUNNER_SRC="$PWD/../.s648-runner"
RUNNER_REV=REPLACE_WITH_MERGED_MAIN_SHA
mkdir -p "$RUNNER_SRC"
git -C "$RUNNER_SRC" init -q
git -C "$RUNNER_SRC" fetch --depth 1 https://github.com/civic-tech-pioneer/attitudes.git "$RUNNER_REV"
git -C "$RUNNER_SRC" checkout --detach -f FETCH_HEAD
cargo test --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
cargo build --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
"$RUNNER_SRC/runner/target/debug/attitudes-release-runner" --identity per-mod --pick-providers --port 0 /absolute/built/provider /absolute/built/consumer
```

`--port 0` asks the OS for a free localhost port and is the default. `--help` lists the options. Startup takes about 15 seconds. The runner prints one JSON ready line: `{"port": N, "mods": [{"identity": "<key>/<slug>", "local": "<local-name>", "url": "http://<local-name>.localhost:N/", "change": "new|update|unchanged"}]}`. Mods are sorted by slug. To call a mod, POST `{"fn":"probe.identity","args":{}}` to `http://127.0.0.1:N/call` with `Host: <local-name>.localhost:N` and `Origin: <url>`; the response is `{"value": ...}`. Stop with SIGINT or SIGTERM; exit is 0. A startup error exits 1 and prints `runner: …` on stderr. `tests/s648_served.py` shows the full request and stop flow.

CI measured a cold `cargo test` at 2m29s and the following `cargo build` at 3s. A 4-CPU cloud box measured 4m10s cold before the two Cargo cuts; cached test and build take about 0.4s. The debug `target` cache was 4.9 GB before disabling debug symbols; the rebuilt executable here is 172 MB. This workspace's 9.1 GB `target` contains artifacts from both profiles, so it does not measure a fresh cache. The full gate at the prior head took 12m11s on CI, versus about 8m30s before the runner. After the cuts and the review regressions, this cloud's full gate took 10m22s with a warm Cargo cache. These are different cache conditions, so the change in CI time remains unmeasured. The runner's cold Cargo test and clippy compiles are the main gate cost; the additional served and review checks protect identity isolation and temporary-key cleanup.
