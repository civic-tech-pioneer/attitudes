#!/bin/sh
# check.sh: this repository's whole gate, runnable by anyone from a clone with plain cargo, npm and
# watane-dev, Python Playwright and its Chromium browser; the factory's gate calls it too (factory/config.toml). It checks what exists and skips
# the rest, so it passes on a repository that has only its specs.
set -eu
cd "$(dirname "$0")"
step() { echo "== $*"; "$@"; }
[ -f .claude/factory/check-docs.sh ] && step sh .claude/factory/check-docs.sh
if [ -f runner/Cargo.toml ]; then
  step cargo +nightly fmt --manifest-path runner/Cargo.toml --check
  step cargo test --manifest-path runner/Cargo.toml --locked
  step cargo clippy --manifest-path runner/Cargo.toml --all-targets --locked -- -D warnings
  step cargo build --manifest-path runner/Cargo.toml --locked
fi
if [ -f attitudes-agg/Cargo.toml ]; then
  step cargo +nightly fmt --manifest-path attitudes-agg/Cargo.toml --check
  step cargo test --manifest-path attitudes-agg/Cargo.toml
  step cargo clippy --manifest-path attitudes-agg/Cargo.toml --all-targets -- -D warnings
fi
if [ -f logic/Cargo.toml ]; then
  step cargo +nightly fmt --manifest-path logic/Cargo.toml --check  # nightly: rustfmt.toml options
  step cargo clippy --manifest-path logic/Cargo.toml --all-targets -- -D warnings
  if command -v cargo-deny >/dev/null; then
    step cargo deny --manifest-path logic/Cargo.toml check bans licenses sources
  else echo "== cargo-deny not installed: skipped"; fi
fi
if [ -f wit/world.wit ]; then
  # Keep npm dependencies outside the mod while watane-dev scans it, then restore them.
  # The sibling stash stays on the same filesystem, so mv is a rename even on interrupt.
  NODE_MODULES_TEMP=$(mktemp -d ../.attitudes-node-modules.XXXXXX)
  # A canonical writable sibling path lets watane-dev resolve its isolated home under the cloud sandbox.
  WATANE_HOME=$(mktemp -d "$(dirname "$PWD")/.attitudes-watane-home.XXXXXX"); export WATANE_HOME
  AGENT_MOCK_TEMP=$(mktemp -d)
  [ ! -f .watane-dev.json ] || cp .watane-dev.json "$AGENT_MOCK_TEMP/old-config"
  trap 'if [ -f "$AGENT_MOCK_TEMP/old-config" ]; then cp "$AGENT_MOCK_TEMP/old-config" .watane-dev.json; else rm -f .watane-dev.json; fi; if [ -d "$NODE_MODULES_TEMP/node_modules" ]; then mv "$NODE_MODULES_TEMP/node_modules" ui-src/node_modules; fi; rmdir "$NODE_MODULES_TEMP"; rm -rf "$WATANE_HOME" "$AGENT_MOCK_TEMP"' EXIT
  trap 'exit 129' HUP
  trap 'exit 130' INT
  trap 'exit 143' TERM
  if [ -d ui-src/node_modules ]; then mv ui-src/node_modules "$NODE_MODULES_TEMP/node_modules"; fi
  AGENT_MOCK_DIR=$(python3 tests/role_mock.py --prepare "$AGENT_MOCK_TEMP")
  export AGENT_MOCK_DIR
  # S406: the gate runs on exactly the watane release the CI workflow pins.
  [ "$(watane-dev --version)" = "watane-dev 0.2.0" ] || { echo "check.sh: needs watane-dev 0.2.0, found $(watane-dev --version)" >&2; exit 1; }
  step watane-dev doctor --json
  step watane-dev test --json
  step watane-dev test --json --dir "$AGENT_MOCK_DIR"
  step watane-dev test --json --dir tests/fixtures/s648/consumer
  step watane-dev test --json --dir tests/fixtures/s661/owner-refusals
  step python3 -m unittest tests.s648_runner_review
  step python3 tests/s648_served.py
  step python3 -m unittest tests.package_consistency
  step watane-dev test --json --dir tests/fixtures/release-upgrade/consumer
  step python3 tests/release_upgrade.py
  [ ! -f tests/fixtures/consumer/mod.toml ] || step watane-dev test --json --dir tests/fixtures/consumer
  step python3 tests/conformance.py
  step python3 tests/regress_S626_old_consumer.py
  step python3 tests/aggregate.py
  step python3 tests/copy_agg.py
  step python3 scripts/copy-agg.py 5e9fdcd3515a91c16bde7dfb5570bfc9766c9243 tests/fixtures/aggregate --blob 3757fe9db811fb3e9cdb8281f8d1cd2860686ef3 --check
  step cargo +nightly fmt --manifest-path tests/fixtures/aggregate/logic/Cargo.toml --check
  step cargo clippy --manifest-path tests/fixtures/aggregate/logic/Cargo.toml --all-targets -- -D warnings
  step watane-dev test --json --dir tests/fixtures/aggregate
  step python3 tests/fixture_aggregate.py
  step python3 tests/role_mock.py
  step python3 tests/regress_S533_old_consumer.py
  step python3 tests/regress_S601_epoch.py
  step python3 tests/regress_s329_r4.py
  step python3 tests/regress_s340.py
  step python3 tests/regress_s397_c10.py
  step python3 tests/regress_s406_pin.py
  if [ -d "$NODE_MODULES_TEMP/node_modules" ]; then mv "$NODE_MODULES_TEMP/node_modules" ui-src/node_modules; fi
fi
if [ -f ui-src/package.json ]; then
  step python3 scripts/copy-ui-kit.py ui-src --check
  step python3 tests/copy_ui_kit.py
  ( cd ui-src && step npm ci && step npm run typecheck && step npm test && step npm run build )
  step git diff --exit-code -- ui  # the built page is committed: a stale ui/ fails
  step python3 tests/offline_s384.py
  step python3 -m unittest tests.offline_s384_test
fi
echo "check.sh: ok"
