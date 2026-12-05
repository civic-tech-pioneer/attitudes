"""Reject remote page assets and request literals (TECHNICAL 6, F-SAF-2)."""
import re
import sys
from pathlib import Path

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / 'ui'
files = [root / 'index.html', *(path for path in (root / 'assets').rglob('*')
                               if path.suffix in {'.css', '.js', '.mjs'})]
assert files and all(path.exists() for path in files), 'built page is missing'
for path in files:
    source = path.read_text().replace(r'\/', '/')
    # Font licences are separate .txt assets; runnable HTML/CSS/JS has no remote URL.
    if path.suffix == '.html':
        bad = re.search(r'(?:(?:https?|wss?):)?//', source, re.I)
    elif path.suffix == '.css':
        bad = re.search(r'@import\b|(?:(?:https?|wss?):)?//', source, re.I)
    else:
        namespaces = {'http://www.w3.org/1998/Math/MathML', 'http://www.w3.org/2000/svg'}
        bad = next((match for match in re.finditer(r'''(["'`])((?:(?:https?|wss?):)?//[^"'`]+)\1''', source, re.I)
                    if match.group(2) not in namespaces), None)
    assert bad is None, f'remote reference in {path}: {bad.group(0) if bad else ""}'
print('S384 offline assets: local references only')
