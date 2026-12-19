"""S601: the pinned toolchain assembles attitudes into a WASI 0.3 consumer closure."""

import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
FIXTURE = ROOT / "tests/fixtures/consumer"


def main():
    world = (ROOT / "wit/world.wit").read_text()
    fixture_clocks = (FIXTURE / "wit/deps/wasi-clocks/clocks.wit").read_text()
    fixture_random = (FIXTURE / "wit/deps/wasi-random/random.wit").read_text()
    assert "wasi:random" not in world, "attitudes must not import wasi:random"
    assert "import wasi:clocks/" not in world, "the pinned unit runner cannot link a direct 0.3 clock import"
    assert not (ROOT / "wit/deps/wasi-random").exists()
    assert "package wasi:clocks@0.3.0;" in fixture_clocks
    assert "now: func() -> instant;" in fixture_clocks
    assert "package wasi:random@0.3.0;" in fixture_random, "consumer closure must carry triage's random package"

    with tempfile.TemporaryDirectory(prefix="s601-consumer-", dir=ROOT.parent) as temp:
        scratch = Path(temp)
        consumer = scratch / "consumer"
        provider = scratch / "attitudes"
        shutil.copytree(FIXTURE, consumer, ignore=shutil.ignore_patterns("target", "logic.wasm", ".watane-dev.json"))
        shutil.copytree(ROOT / "wit", provider / "wit")
        shutil.copytree(ROOT / "logic", provider / "logic", ignore=shutil.ignore_patterns("target"))
        shutil.copy(ROOT / "mod.toml", provider / "mod.toml")
        shutil.copy(ROOT / "deps.json", provider / "deps.json")
        agent = Path(os.environ.get("AGENT_MOCK_DIR", ROOT.parent / "agentic-harness/mock")).resolve()
        (provider / ".watane-dev.json").write_text(json.dumps({"local_providers": {"agent": str(agent)}}))
        shutil.rmtree(consumer / "wit/deps/attitudes")
        (consumer / "deps.json").write_text("{}\n")
        env = dict(os.environ, WATANE_HOME=str(Path(temp) / "home"))
        (Path(temp) / "home").mkdir()
        result = subprocess.run(
            ["watane-dev", "add", str(provider), "--json"],
            cwd=consumer, env=env, text=True, capture_output=True,
        )
        assert result.returncode == 0, result.stdout + result.stderr
        assert "mods:attitudes" in json.loads((consumer / "deps.json").read_text())
        assert (consumer / "wit/deps/attitudes/attitudes.wit").is_file()
    print("S601: WASI 0.3 consumer assembled with pinned watane-dev")


if __name__ == "__main__":
    main()
