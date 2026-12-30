"""Keep the package's current identity consistent (TECHNICAL 1; store TECHNICAL 7)."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = re.compile(r'^package mods:attitudes@(\d+\.\d+\.\d+);$', re.MULTILINE)
CURRENT = re.compile(r'`mods:attitudes@(\d+\.\d+\.\d+)`')


def declarations(text: str) -> str:
    return '\n'.join(line.strip() for line in text.splitlines()
                     if line.strip() and not line.lstrip().startswith('///')
                     and not line.lstrip().startswith('//'))


class PackageConsistency(unittest.TestCase):
    def test_package_files_and_current_design_agree(self):
        package_files = (ROOT / 'wit/attitudes.wit', ROOT / 'wit/world.wit')
        versions = []
        for path in package_files:
            matches = PACKAGE.findall(path.read_text())
            self.assertEqual(len(matches), 1, path)
            versions.extend(matches)
        self.assertEqual(len(set(versions)), 1, versions)
        version = versions[0]
        for path in (ROOT / 'design/store/TECHNICAL.md', ROOT / 'design/sharing/TECHNICAL.md'):
            current = CURRENT.findall(path.read_text())
            self.assertTrue(current, path)
            self.assertEqual(set(current), {version}, path)
        source = declarations((ROOT / 'wit/attitudes.wit').read_text())
        for path in (ROOT / 'tests/fixtures').glob('**/wit/deps/attitudes/attitudes.wit'):
            copy = path.read_text()
            matches = PACKAGE.findall(copy)
            self.assertEqual(len(matches), 1, path)
            normalized = PACKAGE.sub('package mods:attitudes@VERSION;', declarations(copy))
            canonical = PACKAGE.sub('package mods:attitudes@VERSION;', source)
            if normalized == canonical:
                self.assertEqual(matches[0], version, path)


if __name__ == '__main__':
    unittest.main()
