"""F-SHR-8: C10 contract coverage for the three-home sharing journey."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
called = {s.get('call') for f in sorted((ROOT / 'tests').glob('*.json')) for s in json.loads(f.read_text())['steps']}
missing = sorted({'sharing.spaces', 'sharing.members', 'sharing.refresh', 'sharing.pending', 'sharing.share', 'owner.invite'} - called)
assert not missing, f'C10 calls with no contract step: {missing}'
