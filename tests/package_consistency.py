"""Keep the package's current identity consistent (TECHNICAL 1; store TECHNICAL 7)."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = re.compile(r'^package mods:attitudes@(\d+\.\d+\.\d+);$', re.MULTILINE)
CURRENT = re.compile(r'`mods:attitudes@(\d+\.\d+\.\d+)`')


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


if __name__ == '__main__':
    unittest.main()
