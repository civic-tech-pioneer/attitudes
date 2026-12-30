"""F-AGT-6: a consumer compiled against pre-S626 C1 still links and runs."""
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

import conformance

ROOT = Path(__file__).resolve().parents[1]
BASE = "16a2c0de5734a6125f17f0d3cbc0ae8819293ba7"
FIXTURE = ROOT / "tests/fixtures/consumer"


def main():
    with tempfile.TemporaryDirectory(prefix=".s626-old-", dir=ROOT.parent) as directory:
        old = Path(directory) / "consumer"
        shutil.copytree(FIXTURE, old, ignore=shutil.ignore_patterns("target", "logic.wasm"))
        for name in ("wit/world.wit", "wit/deps/attitudes/attitudes.wit", "wit/deps/attitudes/world.wit", "logic/src/lib.rs"):
            path = f"tests/fixtures/consumer/{name}"
            original = subprocess.check_output(["git", "show", f"{BASE}:{path}"], cwd=ROOT)
            (old / name).write_bytes(original)
        (old / ".watane-dev.json").write_text(json.dumps({"local_providers": {"attitudes": str(ROOT)}}))
        preview = None
        try:
            process = subprocess.run(["watane-dev", "serve", "--json", "--dir", str(old)],
                                     cwd=ROOT, capture_output=True, text=True, check=True)
            response = json.loads(process.stdout.splitlines()[-1])
            assert response["ok"], response
            preview = response["result"]
            assert conformance.mcp(preview, "ping") is True
            assert conformance.mcp(preview, "declare") is True
            conformance.approve(preview, conformance.SPACE,
                [conformance.ITEM, conformance.COMPARE, conformance.SCORE, conformance.WORK],
                [conformance.ITEM, conformance.COMPARE, conformance.SCORE, conformance.WORK])
            assert conformance.mcp(preview, "run") is True
        finally:
            if preview is not None:
                subprocess.run(["watane-dev", "serve", "--stop", "--dir", str(old)],
                               cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    print("regress_S626_old_consumer: pre-S626 C1 consumer links and runs")


if __name__ == "__main__":
    main()
