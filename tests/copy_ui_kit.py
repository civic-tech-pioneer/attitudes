"""Verify reproducible shared UI kit copies (TECHNICAL 6)."""
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / 'scripts/copy-ui-kit.py'


class CopyUiKitTest(unittest.TestCase):
    def test_regress_S384_pinned_kit_check_relative_consumer(self):
        old = subprocess.check_output(['git', 'show', '8cf96f593cfbbe52ad906a0d0cfe18069a5f0baa:ui-kit/src/index.tsx'], cwd=ROOT)
        with tempfile.TemporaryDirectory() as temp:
            repo = pathlib.Path(temp) / 'rating'
            subprocess.run(['python3', str(SCRIPT), str(repo / 'ui-src')], check=True)
            (repo / 'ui-src/src/kit/index.tsx').write_bytes(old)
            result = subprocess.run(['python3', str(SCRIPT), 'ui-src', '--check'], cwd=repo, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_ac4_F_SHW_5_pinned_sibling_copy_stays_checkable_until_wiring_slice(self):
        # Both capability repos ship the kit from attitudes main before S384.
        old = subprocess.check_output(['git', 'show', '8cf96f593cfbbe52ad906a0d0cfe18069a5f0baa:ui-kit/src/index.tsx'], cwd=ROOT)
        with tempfile.TemporaryDirectory() as temp:
            consumer = pathlib.Path(temp) / 'rating/ui-src'
            subprocess.run(['python3', str(SCRIPT), str(consumer)], cwd=ROOT, check=True)
            target = consumer / 'src/kit/index.tsx'
            target.write_bytes(old)
            self.assertEqual(subprocess.run(['python3', str(SCRIPT), str(consumer), '--check'], cwd=ROOT).returncode, 0)
            target.write_bytes(old + b'// drift\n')
            self.assertEqual(subprocess.run(['python3', str(SCRIPT), str(consumer), '--check'], cwd=ROOT).returncode, 1)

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
