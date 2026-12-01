#!/bin/sh
# check.sh: this repository's whole gate, runnable by anyone from a clone with plain cargo, npm and
# watane-dev; the factory's gate calls it too (factory/config.toml). It checks what exists and skips
# the rest, so it passes on a repository that has only its specs.
set -eu
cd "$(dirname "$0")"
step() { echo "== $*"; "$@"; }
[ -f .claude/factory/check-docs.sh ] && step sh .claude/factory/check-docs.sh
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
  rm -rf ui-src/node_modules  # watane-dev scans the whole mod and rejects npm executable symlinks
  WATANE_HOME=$(mktemp -d); export WATANE_HOME; trap 'rm -rf "$WATANE_HOME"' EXIT  # never the real home
  step watane-dev doctor --json
  step watane-dev test --json
  [ ! -f tests/fixtures/consumer/mod.toml ] || step watane-dev test --json --dir tests/fixtures/consumer
  step python3 tests/conformance.py
  step python3 tests/aggregate.py
  step python3 tests/copy_agg.py
  step python3 scripts/copy-agg.py de89386e0f7b55fc5abf7553dd6634a95cafc6c6 tests/fixtures/aggregate --blob a2c682d44f7b8e6b9f89fefbd800078d4fad6bc9 --check
  step cargo +nightly fmt --manifest-path tests/fixtures/aggregate/logic/Cargo.toml --check
  step cargo clippy --manifest-path tests/fixtures/aggregate/logic/Cargo.toml --all-targets -- -D warnings
  step watane-dev test --json --dir tests/fixtures/aggregate
  step python3 tests/fixture_aggregate.py
fi
if [ -f ui-src/package.json ]; then
  ( cd ui-src && step npm ci && step npm run typecheck && step npm test && step npm run build )
  step git diff --exit-code -- ui  # the built page is committed: a stale ui/ fails
fi
echo "check.sh: ok"
