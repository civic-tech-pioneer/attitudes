"""S406-1: attitudes pins watane v0.1.5-rc.1 exactly (TECHNICAL 8.7; F-SHR-5)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = "0.1.5-rc.1"
SHA256 = "1259369776a83141cc18b686af1c6f5e5117b11a8db34747877872b58cc508c2"

# AC1: the CI workflow downloads that release and checks its archive digest.
workflow = (ROOT / ".github/workflows/factory-ci.yml").read_text()
assert re.search(rf"WATANE_VERSION: {re.escape(VERSION)}\n", workflow), "workflow version pin"
assert re.search(rf"WATANE_SHA256: {SHA256}\n", workflow), "workflow sha256 pin"

# AC2: the vendored host WIT is the release's, with P21's followed-read and its grant.
host = (ROOT / "wit/deps/watane-host/host.wit").read_text()
assert "interface followed-read {" in host, "host.wit lacks followed-read"
assert "get: func(key: string, path: string) -> result<response, error>;" in host
assert "picked-folder, followed-read }" in host, "host.wit grant variant lacks followed-read"

# The fixture mods vendor the same release's host WIT (watane-dev writes it on test).
for fixture in ("aggregate", "consumer"):
    assert (ROOT / f"tests/fixtures/{fixture}/wit/deps/watane-host/host.wit").read_text() == host, fixture

# AC3: the gate refuses another watane-dev release.
check = (ROOT / "check.sh").read_text()
assert f'"$(watane-dev --version)" = "watane-dev {VERSION}"' in check, "check.sh version guard"
assert "tests/regress_s406_pin.py" in check, "check.sh runs this test"
print("regress_s406_pin: ok")
