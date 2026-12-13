"""S406-1: attitudes pins watane v0.1.5-rc.8 exactly (TECHNICAL 8.7; F-SHR-5)."""
import os
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = "0.1.5-rc.8"
SHA256 = "2f23b6690d745bf4d69c7fffc741ce85c574e995fa8f2497f3ccbf12c5ef9457"

# AC1: the CI workflow downloads that release and checks its archive digest.
workflow = (ROOT / ".github/workflows/factory-ci.yml").read_text()
assert re.search(rf"WATANE_VERSION: {re.escape(VERSION)}\n", workflow), "workflow version pin"
assert re.search(rf"WATANE_SHA256: {SHA256}\n", workflow), "workflow sha256 pin"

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
