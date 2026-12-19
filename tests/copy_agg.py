"""Verify checked aggregate copies reject drift and survive squash (TECHNICAL 1)."""
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
COMMIT = 'b82fbd1186da48c6932af72533a5b259b89b1874'
BLOB = 'b6bdcd408ea7d53b6387d45fe404c495a5396bbe'


def run(script, commit, consumer, root, *options):
    return subprocess.run(['python3', str(script), commit, str(consumer),
                           '--blob', BLOB, *options], cwd=root, capture_output=True, text=True)


class CopyAggTest(unittest.TestCase):
    def _assert_drift_check(self, root):
        with tempfile.TemporaryDirectory() as temp:
            consumer = pathlib.Path(temp)
            (consumer / 'logic').mkdir()
            (consumer / 'mod.toml').write_text('name = "probe"\n')
            (consumer / 'logic/Cargo.toml').write_text('[package]\nname = "probe"\n')
            script = root / 'scripts/copy-agg.py'
            head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
            blob = subprocess.check_output(['git', 'rev-parse', 'HEAD:attitudes-agg/src/lib.rs'], cwd=root, text=True).strip()
            def at_head(*options):
                return subprocess.run(['python3', str(script), head, str(consumer), '--blob', blob, *options], cwd=root, capture_output=True, text=True)
            create = at_head()
            self.assertEqual(create.returncode, 0, create.stderr)
            self.assertEqual(at_head('--check').returncode, 0)
            target = consumer / 'logic/src/attitudes_agg/mod.rs'
            target.write_text(target.read_text() + '// drift\n')
            self.assertEqual(at_head('--check').returncode, 1)

    def test_check_rejects_changed_copy(self):
        self._assert_drift_check(ROOT)

    def test_blob_survives_squash_without_origin_commit(self):
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp) / 'squashed'
            root.mkdir()
            (root / 'scripts').mkdir()
            (root / 'attitudes-agg/src').mkdir(parents=True)
            (root / 'consumer/logic').mkdir(parents=True)
            shutil.copyfile(ROOT / 'scripts/copy-agg.py', root / 'scripts/copy-agg.py')
            (root / 'attitudes-agg/src/lib.rs').write_bytes(subprocess.check_output(['git', 'cat-file', 'blob', BLOB], cwd=ROOT))
            (root / 'consumer/mod.toml').write_text('name = "probe"\n')
            (root / 'consumer/logic/Cargo.toml').write_text('[package]\nname = "probe"\n')
            destination = root / 'consumer/logic/src/attitudes_agg/mod.rs'
            destination.parent.mkdir(parents=True)
            shutil.copyfile(ROOT / 'tests/fixtures/aggregate/logic/src/attitudes_agg/mod.rs', destination)
            subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.com',
                            'commit', '-qm', 'squashed'], cwd=root, check=True)
            result = run(root / 'scripts/copy-agg.py', COMMIT, root / 'consumer', root, '--check')
            self.assertEqual(result.returncode, 0, result.stderr)
            clone = pathlib.Path(temp) / 'plain-clone'
            subprocess.run(['git', 'clone', '-q', '--no-local', '--single-branch', str(root), str(clone)], check=True)
            self._assert_drift_check(clone)

    def test_fallback_commit_rejects_header_injection(self):
        with tempfile.TemporaryDirectory() as temp:
            consumer = pathlib.Path(temp)
            (consumer / 'logic').mkdir()
            (consumer / 'mod.toml').write_text('name = "probe"\n')
            (consumer / 'logic/Cargo.toml').write_text('[package]\nname = "probe"\n')
            result = run(ROOT / 'scripts/copy-agg.py', 'missing\n// injected', consumer, ROOT, '--check')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('commit must be a Git object ID', result.stderr)


if __name__ == '__main__':
    unittest.main()
