"""F-SHR-8: C10 contract coverage for the three-home sharing journey."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
steps = [
    step
    for path in sorted((ROOT / "tests").glob("*.json"))
    for step in json.loads(path.read_text())["steps"]
]
called = {step.get("call") for step in steps}
missing = sorted(
    {
        "sharing.spaces",
        "sharing.members",
        "sharing.refresh",
        "sharing.pending",
        "sharing.share",
        "owner.invite",
    }
    - called
)
assert not missing, f"C10 calls with no contract step: {missing}"
assert any(
    step.get("call") == "sharing.share" and "ok" in step.get("returns", {})
    for step in steps
), "C10 needs an asserted successful share"
assert any(
    step.get("call") == "owner.invite" and "ok" in step.get("returns", {})
    for step in steps
), "C10 needs an asserted successful invite"
cleo = json.loads((ROOT / "tests/sharing_c10_cleo.json").read_text())["steps"]
assert any(
    step.get("call") == "api.current" and step.get("returns", {}).get("ok")
    for step in cleo
), "Cleo's home needs an asserted shared current result"
