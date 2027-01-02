"""Keep the package's current identity consistent (TECHNICAL 1; store TECHNICAL 7)."""
from pathlib import Path
import re
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = re.compile(r'^package mods:attitudes@(\d+\.\d+\.\d+);$', re.MULTILINE)
CURRENT = re.compile(r'`mods:attitudes@(\d+\.\d+\.\d+)`')


def declarations(text: str) -> str:
    return '\n'.join(line.strip() for line in text.splitlines()
                     if line.strip() and not line.lstrip().startswith('///')
                     and not line.lstrip().startswith('//'))


class PackageConsistency(unittest.TestCase):
    def test_s665_public_consumer_interfaces_match_published_0_2_1(self):
        # S665 outcome 6: published api, sharing and changes signatures are unchanged.
        published = subprocess.check_output(['git', 'show', 'ccbbdcf8a6f477039ddf9254bc3983af56562809:wit/attitudes.wit'], cwd=ROOT, text=True)
        current = (ROOT / 'wit/attitudes.wit').read_text()
        for name in ('api', 'sharing', 'changes'):
            block = lambda text: text.split(f'interface {name} {{', 1)[1].split('\n}', 1)[0]
            self.assertEqual(block(current), block(published), name)

    def test_package_files_and_current_design_agree(self):
        package_files = (ROOT / 'wit/attitudes.wit', ROOT / 'wit/world.wit')
        versions = []
        for path in package_files:
            matches = PACKAGE.findall(path.read_text())
            self.assertEqual(len(matches), 1, path)
            versions.extend(matches)
        self.assertEqual(len(set(versions)), 1, versions)
        version = versions[0]
        self.assertEqual(version, '0.2.2')  # S665 outcome 1: the release has this exact identity.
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
