"""Review regressions for the signed-release runner (TECHNICAL 10; F-SAF-1)."""
import json
import os
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / 'runner/target/debug/attitudes-release-runner'
AGENT = Path(os.environ.get('AGENT_MOCK_DIR', ROOT.parent / 'agentic-harness/mock'))
CONSUMER = ROOT / 'tests/fixtures/s648/consumer'


class RunnerReview(unittest.TestCase):
    def test_adv_S648_per_mod_null_pin_names_own_publisher(self):
        # F1.1: publish pins null dependencies to the consumer's own key.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            cwd = Path(parent) / 'cwd'
            cwd.mkdir()
            env = {**os.environ, 'TMPDIR': parent}
            process = subprocess.Popen(
                [str(RUNNER), '--identity', 'per-mod', str(AGENT), str(ROOT), str(CONSUMER)],
                cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                line = process.stdout.readline()
                self.assertTrue(line, 'runner did not print ready')
                ready = json.loads(line)
                consumer = next(mod for mod in ready['mods'] if mod['identity'].endswith('/s648-probe'))
                own_key = consumer['identity'].split('/')[0]
                pins = [json.loads(p.read_text()) for p in Path(parent).glob('.tmp*/**/deps.json')]
                pins = [p['mods:attitudes'] for p in pins if 'mods:attitudes' in p]
                self.assertTrue(pins, 'staged deps.json was not found under TMPDIR')
                self.assertTrue(all(pin == own_key for pin in pins), (own_key, pins))
            finally:
                process.send_signal(signal.SIGTERM)
                process.communicate(timeout=10)

    def test_ac4_stop_during_startup_removes_home(self):
        # F1.2: interruption before ready drops the home and signing keys.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            cwd = Path(parent) / 'cwd'
            cwd.mkdir()
            env = {**os.environ, 'TMPDIR': parent}
            process = subprocess.Popen(
                [str(RUNNER), '--identity', 'per-mod', str(AGENT), str(ROOT)],
                cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                deadline = time.monotonic() + 30
                while time.monotonic() < deadline and not any(p.name.startswith('.tmp') for p in Path(parent).iterdir()):
                    if process.poll() is not None:
                        self.fail(f'runner exited before temporary home: {process.stderr.read()!r}')
                    time.sleep(0.05)
                self.assertTrue(any(p.name.startswith('.tmp') for p in Path(parent).iterdir()))
                process.send_signal(signal.SIGTERM)
                process.communicate(timeout=30)
                left = [p.name for p in Path(parent).iterdir() if p.name != 'cwd']
                self.assertFalse(left, f'runner stopped before ready left {left} (exit {process.returncode})')
                self.assertIn(process.returncode, (0, 143))
            finally:
                if process.poll() is None:
                    process.kill()
                    process.communicate()

    def test_ac4_invalid_folder_reports_error_and_cleans(self):
        # F1.2: startup failure is nonzero and explains the bad folder.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            env = {**os.environ, 'TMPDIR': parent}
            result = subprocess.run(
                [str(RUNNER), '--identity', 'shared', str(Path(parent) / 'missing')],
                cwd=parent, env=env, capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('runner: mod folder missing:', result.stderr)
            self.assertEqual(list(Path(parent).iterdir()), [])


if __name__ == '__main__':
    unittest.main()
