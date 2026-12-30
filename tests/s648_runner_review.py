"""Review regressions for the signed-release runner (TECHNICAL 10; F-SAF-1)."""
import json
import os
import shutil
import signal
import subprocess
import tempfile
import time
import unittest
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / 'runner/target/debug/attitudes-release-runner'
AGENT = Path(os.environ.get('AGENT_MOCK_DIR', ROOT.parent / 'agentic-harness/mock'))
CONSUMER = ROOT / 'tests/fixtures/s648/consumer'


class RunnerReview(unittest.TestCase):
    def test_regress_S648_prepare_builds_agent(self):
        # F2.1(a): the README must name the build after --prepare.
        readme = (ROOT / 'runner/README.md').read_text()
        self.assertIn('watane-dev test --dir "$AGENT_DIR"', readme)
        with tempfile.TemporaryDirectory() as scratch:
            config = ROOT / '.watane-dev.json'
            previous = config.read_bytes() if config.exists() else None
            try:
                result = subprocess.run(
                    ['python3', str(ROOT / 'tests/role_mock.py'), '--prepare', scratch],
                    env={key: value for key, value in os.environ.items() if key != 'AGENT_MOCK_DIR'},
                    capture_output=True, text=True, check=True, timeout=60)
                agent = Path(result.stdout.strip())
                self.assertFalse((agent / 'logic.wasm').exists())
                subprocess.run(['watane-dev', 'test', '--dir', str(agent)],
                               capture_output=True, text=True, check=True, timeout=120)
                self.assertTrue((agent / 'logic.wasm').is_file())
            finally:
                if previous is None:
                    config.unlink(missing_ok=True)
                else:
                    config.write_bytes(previous)

    def test_regress_S648_readme_call(self):
        # F2.1(b): the documented headers must make the real /call work.
        readme = (ROOT / 'runner/README.md').read_text()
        self.assertIn('Origin: <url without its trailing slash>', readme)
        self.assertIn('Content-Type: application/json', readme)
        process = subprocess.Popen(
            [str(RUNNER), '--identity', 'local', str(ROOT), str(CONSUMER), str(AGENT)],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            line = process.stdout.readline()
            self.assertTrue(line, 'runner did not print ready')
            ready = json.loads(line)
            mod = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
            request = urllib.request.Request(
                f"http://127.0.0.1:{ready['port']}/call",
                json.dumps({'fn': 'probe.identity', 'args': {}}).encode(),
                headers={'Host': f"{mod['local']}.localhost:{ready['port']}",
                         'Origin': mod['url'].rstrip('/'), 'Content-Type': 'application/json'})
            self.assertEqual(json.load(urllib.request.urlopen(request))['value'], mod['identity'])
        finally:
            process.send_signal(signal.SIGTERM)
            process.communicate(timeout=15)

    def test_per_mod_null_pin_is_missing_without_pick(self):
        # F1.1: let the host report its own missing-provider reason.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            result = subprocess.run(
                [str(RUNNER), '--identity', 'per-mod', str(AGENT), str(ROOT)],
                env={**os.environ, 'TMPDIR': parent}, capture_output=True, text=True, timeout=60)
            self.assertEqual(result.returncode, 1)
            self.assertIn('runner: missing providers:', result.stderr)
            self.assertIn('needed by', result.stderr)
            self.assertEqual(list(Path(parent).iterdir()), [])

    def test_help_lists_port_and_home(self):
        result = subprocess.run([str(RUNNER), '--help'], capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0)
        self.assertIn('--port', result.stdout)
        self.assertIn('--home', result.stdout)

    def test_adv_S648_per_mod_null_pin_names_own_publisher(self):
        # F1.1: publish pins null dependencies to the consumer's own key.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent, tempfile.TemporaryDirectory(dir=ROOT.parent) as cwd_parent:
            cwd = Path(cwd_parent) / 'cwd'
            cwd.mkdir()
            env = {**os.environ, 'TMPDIR': parent}
            process = subprocess.Popen(
                [str(RUNNER), '--identity', 'per-mod', '--pick-providers', str(AGENT), str(ROOT), str(CONSUMER)],
                cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                line = process.stdout.readline()
                self.assertTrue(line, 'runner did not print ready')
                ready = json.loads(line)
                self.assertEqual([p.name for p in Path(cwd_parent).iterdir()], ['cwd'])
                self.assertEqual(len(list(Path(parent).glob('.tmp*/home'))), 1)
                consumer = next(mod for mod in ready['mods'] if mod['identity'].endswith('/s648-probe'))
                own_key = consumer['identity'].split('/')[0]
                pins = [json.loads(p.read_text()) for p in Path(parent).glob('.tmp*/**/deps.json')]
                pins = [p['mods:attitudes'] for p in pins if 'mods:attitudes' in p]
                self.assertTrue(pins, 'staged deps.json was not found under TMPDIR')
                self.assertTrue(all(pin == own_key for pin in pins), (own_key, pins))
            finally:
                process.send_signal(signal.SIGTERM)
                _, errors = process.communicate(timeout=10)
                self.assertIn(f"pin {own_key}/attitudes to ", errors)

    def test_explicit_publisher_pin_uses_kept_key(self):
        # F1.1: the first kept run gives the test a real provider key.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            home = Path(parent) / 'kept'
            env = {**os.environ, 'TMPDIR': parent}
            args = [str(RUNNER), '--identity', 'per-mod', '--pick-providers', '--home', str(home)]
            first = subprocess.Popen([*args, str(AGENT), str(ROOT)], env=env,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            line = first.stdout.readline()
            self.assertTrue(line, 'first run did not print ready')
            provider = next(mod for mod in json.loads(line)['mods'] if mod['local'] == 'attitudes')
            first.send_signal(signal.SIGTERM)
            first.communicate(timeout=10)
            copy = Path(parent) / 'pinned-consumer'
            shutil.copytree(CONSUMER, copy, ignore=shutil.ignore_patterns('target'))
            (copy / 'deps.json').write_text(json.dumps({'mods:attitudes': provider['identity'].split('/')[0]}) + '\n')
            second = subprocess.Popen([*args, str(copy), str(ROOT), str(AGENT)], env=env,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                line = second.stdout.readline()
                self.assertTrue(line, 'explicitly pinned run did not print ready')
                ready = json.loads(line)
                consumer = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
                provider2 = next(mod for mod in ready['mods'] if mod['local'] == 'attitudes')
                self.assertEqual(provider2['identity'], provider['identity'])
                self.assertIn('s648-probe', consumer['identity'])
            finally:
                second.send_signal(signal.SIGTERM)
                second.communicate(timeout=10)

    def test_ac4_stop_during_startup_removes_home(self):
        # F1.2: interruption before ready drops the home and signing keys.
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            cwd = Path(parent) / 'cwd'
            cwd.mkdir()
            env = {**os.environ, 'TMPDIR': parent}
            process = subprocess.Popen(
                [str(RUNNER), '--identity', 'per-mod', '--pick-providers', str(AGENT), str(ROOT)],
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

    def test_unbuilt_folder_error_names_folder(self):
        with tempfile.TemporaryDirectory(dir=ROOT.parent) as parent:
            folder = Path(parent) / 'unbuilt'
            shutil.copytree(CONSUMER, folder, ignore=shutil.ignore_patterns('logic.wasm', 'target'))
            result = subprocess.run([str(RUNNER), '--identity', 'local', str(folder)],
                                    capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 1)
            self.assertIn(str(folder), result.stderr)
            self.assertIn('logic.wasm', result.stderr)


if __name__ == '__main__':
    unittest.main()
