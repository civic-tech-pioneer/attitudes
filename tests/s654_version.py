"""S654 release identity checks (TECHNICAL 1 and store TECHNICAL 7)."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


class ReleaseVersion(unittest.TestCase):
    def test_ac1_package_is_0_2_1(self):
        for path in (ROOT / 'wit/attitudes.wit', ROOT / 'wit/world.wit'):
            self.assertEqual(path.read_text().splitlines()[0], 'package mods:attitudes@0.2.1;')
        for path in (ROOT / 'design/store/TECHNICAL.md', ROOT / 'design/sharing/TECHNICAL.md'):
            self.assertIn('mods:attitudes@0.2.1', path.read_text())
            self.assertNotIn('mods:attitudes@0.2.0', path.read_text())

    def test_ac2_old_consumer_wit_is_kept(self):
        for fixture in ('consumer', 'aggregate', 's648/consumer'):
            path = ROOT / 'tests/fixtures' / fixture / 'wit/deps/attitudes/attitudes.wit'
            self.assertEqual(path.read_text().splitlines()[0], 'package mods:attitudes@0.2.0;')

    def test_ac3_release_note(self):
        self.assertIn('0.2.1', (ROOT / 'design/LOG.md').read_text())


if __name__ == '__main__':
    unittest.main()
