# Signed-release test runner

Build every mod folder first with `watane-dev test --dir <folder>` (watane-dev 0.2.0). Supply the built provider folders as well as consumers. For this repository, `tests/role_mock.py --prepare <scratch-dir>` prints the `agent` mock folder and configures it as attitudes' local provider. Then `watane-dev test --dir <printed folder>` builds the mock; build attitudes and the probe the same way. `logic.wasm` is ignored by git, so a fresh clone needs these build steps.

The runner uses Watane host v0.2.0. It keeps an owner signing key, signs every request, and returns an empty followed-key list; siblings advancing their runner pin to this revision can create offline shared spaces where the former runner failed. `--identity local` installs folders as `local/<slug>`. `shared` signs all releases with one publisher key. `per-mod` signs each mod with its own key, as publish would. Null dependency pins become the publishing key in both signed modes. A cross-publisher null pin therefore leaves the provider missing. `--pick-providers` explicitly binds every missing provider to the one supplied mod of that slug, through the host's plan, and prints each consumer, pin and selected identity on stderr. This also lets a person pick a supplied provider when an explicit publisher pin names a key that was not supplied. Without the flag, explicit publisher pins stay exact. Supply each required provider once if using `--pick-providers`.

`--home <dir>` keeps host state and signing keys across stops. The runner also keeps a separate test owner signing key under that home and supplies an empty followed-key list, so an offline shared space can be made and read across restarts. Its test app grants signing requests; it does not stand for a person approving a real share. Publisher folders are named by slug (with a numeric suffix if that slug is supplied twice), so another build of the same mod keeps its identity. The ready line reports `new`, `update` or `unchanged` for each mod. A newer build under the same `local/<slug>` reads its earlier state; changing from local to a publisher identity is a separate install, not an upgrade. The host can mark a changed build at the same version as `update`; a real publish requires a raised version. Without `--home`, the home is under `TMPDIR` and is removed on SIGINT, SIGTERM and startup errors. SIGKILL relies on the OS to clear `TMPDIR`.

For a gate in another repository, pin a commit **on main** that contains `runner/`. The commit below is the first one that has it. Fetch the commit directly; do not pin a moving PR ref. The builds need a Rust toolchain with the `wasm32-wasip2` target. The following commands can run again with the same checkout and Cargo cache:

```sh
set -e
RUNNER_SRC="$PWD/../.s648-runner"
RUNNER_REV=1dcc6ad56c7823a2ece0af1f1aeffdb1a7c649ed
mkdir -p "$RUNNER_SRC"
git -C "$RUNNER_SRC" init -q
git -C "$RUNNER_SRC" fetch --depth 1 https://github.com/civic-tech-pioneer/attitudes.git "$RUNNER_REV"
git -C "$RUNNER_SRC" checkout --detach -f FETCH_HEAD
cargo test --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
cargo build --manifest-path "$RUNNER_SRC/runner/Cargo.toml" --locked
AGENT_SCRATCH=$(mktemp -d)
AGENT_DIR=$(python3 "$RUNNER_SRC/tests/role_mock.py" --prepare "$AGENT_SCRATCH")
watane-dev test --dir "$AGENT_DIR"
watane-dev test --dir "$RUNNER_SRC"
watane-dev test --dir "$RUNNER_SRC/tests/fixtures/s648/consumer"
"$RUNNER_SRC/runner/target/debug/attitudes-release-runner" --identity per-mod --pick-providers --port 0 "$AGENT_DIR" "$RUNNER_SRC" "$RUNNER_SRC/tests/fixtures/s648/consumer"
```

The last line runs in the foreground. A gate starts it in the background with its output in a file (`… >ready.json & RUNNER_PID=$!`), waits for the ready line there, and stops it with `kill "$RUNNER_PID"`.

`--port 0` asks the OS for a free localhost port and is the default. `--help` lists the options. Startup takes about 15 seconds. The runner prints one JSON ready line in this order: `{"mods": [{"change": "new|update|unchanged", "identity": "<key>/<slug>", "local": "<local-name>", "url": "http://<local-name>.localhost:N/"}], "port": N}`. Mods are sorted by slug. To call a mod, POST `{"fn":"probe.identity","args":{}}` to `http://127.0.0.1:N/call` with `Host: <local-name>.localhost:N`, `Origin: <url without its trailing slash>`, and `Content-Type: application/json`; the response is `{"value": ...}`. The URL in the ready line ends in `/`; remove that slash for `Origin`. Stop with SIGINT or SIGTERM; exit is 0. A startup error exits 1 and prints `runner: …` on stderr, including the folder path if `logic.wasm` is missing. `tests/s648_served.py` shows the full request and stop flow.

CI measured a cold `cargo test` at 2m29s and the following `cargo build` at 3s. A 4-CPU cloud box measured 4m10s cold before the two Cargo cuts; cached test and build take about 0.4s. The debug `target` cache was 4.9 GB before disabling debug symbols; the rebuilt executable here is 172 MB. This workspace's 9.1 GB `target` contains artifacts from both profiles, so it does not measure a fresh cache. The full gate at the prior head took 12m11s on CI, versus about 8m30s before the runner. After the cuts and the review regressions, this cloud's full gate took 10m22s with a warm Cargo cache. These are different cache conditions, so the change in CI time remains unmeasured. The runner's cold Cargo test and clippy compiles are the main gate cost; the additional served and review checks protect identity isolation and temporary-key cleanup.
