"""Verify reproducible shared UI kit copies (TECHNICAL 6)."""
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / 'scripts/copy-ui-kit.py'


class CopyUiKitTest(unittest.TestCase):
    def test_ac3_copy_is_reproducible_and_check_detects_drift(self):
        with tempfile.TemporaryDirectory() as temp:
            destination = pathlib.Path(temp)
            command = ['python3', str(SCRIPT), str(destination)]
            copied = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
            self.assertEqual(copied.returncode, 0, copied.stderr)
            self.assertEqual(subprocess.run(command + ['--check'], cwd=ROOT).returncode, 0)
            target = destination / 'src/kit/index.tsx'
            target.write_text(target.read_text() + '// drift\n')
            self.assertEqual(subprocess.run(command + ['--check'], cwd=ROOT).returncode, 1)
            target.write_text(target.read_text().removesuffix('// drift\n'))
            self.assertEqual(subprocess.run(command + ['--check'], cwd=ROOT).returncode, 0)
            extra = destination / 'src/kit/extra.ts'
            extra.write_text('export {}')
            self.assertEqual(subprocess.run(command + ['--check'], cwd=ROOT).returncode, 1)


if __name__ == '__main__':
    unittest.main()
