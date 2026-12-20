"""S608 AC1/AC2: attitudes pins watane v0.2.0-rc.3 exactly (F-SAF-1)."""
import os
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = "0.2.0-rc.3"
SHA256 = "6625183e8d7140c969f2e4230b629800149621121528a66e21dac4fe74545c43"

# AC1: the CI workflow downloads that release and checks its archive digest.
workflow = (ROOT / ".github/workflows/factory-ci.yml").read_text()
assert re.search(rf"WATANE_VERSION: {re.escape(VERSION)}\n", workflow), "workflow version pin"
assert re.search(rf"WATANE_SHA256: {SHA256}\n", workflow), "workflow sha256 pin"
assert re.search(r'^\s*echo "\$WATANE_SHA256  [^"\n]+" \| sha256sum --check -\s*$', workflow, re.M), "workflow must verify the archive digest"
assert 'rustup target add wasm32-wasip3\n' in workflow, "CI needs the pinned Rust toolchain target"
cloud_setup = (ROOT / '.claude/factory/cloud-setup.sh').read_text()
assert 'watane-dev watane-host' in cloud_setup
assert 'WATANE_SHA256:' in cloud_setup, "cloud setup must read the workflow digest pin"

# AC2: the vendored host WIT is the release's, with P21's followed-read and its grant.
host = (ROOT / "wit/deps/watane-host/host.wit").read_text()
assert "interface followed-read {" in host, "host.wit lacks followed-read"
assert "get: func(key: string, path: string) -> result<response, error>;" in host
assert re.search(r"variant grant \{[^}]*\bfollowed-read\b", host, re.S), "host.wit grant variant lacks followed-read"

# The installed watane-dev is the pinned release, so what it writes is that release's source.
version = subprocess.run(["watane-dev", "--version"], capture_output=True, text=True, check=True).stdout.strip()
assert version == f"watane-dev {VERSION}", f"installed {version!r}, pinned {VERSION}"

# Independent source: the host.wit that `watane-dev new` writes, not only the copies among themselves.
with tempfile.TemporaryDirectory() as tmp:
    env = dict(os.environ, WATANE_HOME=str(Path(tmp) / "home"))
    dest = Path(tmp) / "gen"
    subprocess.run(["watane-dev", "new", "pinprobe", "--dir", str(dest)], env=env, check=True, capture_output=True, text=True)
    generated = (dest / "wit/deps/watane-host/host.wit").read_bytes()

copies = {"wit/deps/watane-host/host.wit": ROOT / "wit/deps/watane-host/host.wit"}
for fixture in ("aggregate", "consumer"):
    rel = f"tests/fixtures/{fixture}/wit/deps/watane-host/host.wit"
    copies[rel] = ROOT / rel
for rel, path in copies.items():
    assert path.read_bytes() == generated, f"{rel} differs from watane-dev {VERSION} new"

# AC3: the gate refuses another watane-dev release.
check = (ROOT / "check.sh").read_text()
assert f'"$(watane-dev --version)" = "watane-dev {VERSION}"' in check, "check.sh version guard"
assert "tests/regress_s406_pin.py" in check, "check.sh runs this test"
print("regress_s406_pin: ok")
