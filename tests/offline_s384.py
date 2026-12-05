"""Reject remote page assets and request literals (TECHNICAL 6, F-SAF-2)."""
import re
import sys
from pathlib import Path

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / 'ui'
files = [root / 'index.html', *root.glob('assets/*.css'), *root.glob('assets/*.js')]
assert files and all(path.exists() for path in files), 'built page is missing'
for path in files:
    source = path.read_text()
    # Font licences may quote URLs, so inspect only runnable references.
    if path.suffix == '.html':
        bad = re.search(r'(?:src|href)=["\'](?:https?:)?//', source, re.I)
    elif path.suffix == '.css':
        bad = re.search(r'url\(\s*["\']?(?:https?:)?//', source, re.I)
    else:
        bad = re.search(r'\b(?:fetch|WebSocket|EventSource|XMLHttpRequest)\s*\(\s*["\'](?:https?:)?//', source)
    assert bad is None, f'remote reference in {path}: {bad.group(0) if bad else ""}'
print('S384 offline assets: local references only')
