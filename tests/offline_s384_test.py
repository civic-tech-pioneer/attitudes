"""Mutation fixtures for the offline asset guard (TECHNICAL 6, F-SAF-2)."""
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCAN = ROOT / 'tests/offline_s384.py'


class OfflineScanTest(unittest.TestCase):
    def scan(self, root):
        return subprocess.run(['python3', str(SCAN), str(root)], capture_output=True, text=True)

    def test_ac2_F_SAF_2_current_build_is_local(self):
        result = self.scan(ROOT / 'ui')
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_ac2_F_SAF_2_remote_forms_are_rejected(self):
        cases = {
            'websocket': ('js', 'new WebSocket("wss://example.test/socket")'),
            'template_fetch': ('js', 'fetch(`https://example.test/data`)'),
            'dynamic_import': ('js', 'import("https://example.test/mod.js")'),
            'beacon': ('js', 'navigator.sendBeacon("https://example.test/ping")'),
            'protocol_relative_fetch': ('js', 'fetch("//example.test/a")'),
            'protocol_relative_websocket': ('js', 'new WebSocket(`//example.test/socket`)'),
            'protocol_relative_import': ('js', 'import("//example.test/mod.js")'),
            'protocol_relative_beacon': ('js', 'navigator.sendBeacon("//example.test/ping")'),
            'escaped_slashes': ('js', r'fetch("https:\/\/example.test/a")'),
            'concatenated_url': ('js', 'fetch("https:" + "//example.test/a")'),
            'unquoted_script': ('html', '<script src=https://example.test/a.js></script>'),
            'protocol_relative_script': ('html', '<script src=//example.test/a.js></script>'),
            'srcset': ('html', '<img srcset="https://example.test/a.png 1x">'),
            'meta_refresh': ('html', '<meta http-equiv="refresh" content="0;url=https://example.test/">'),
            'form_action': ('html', '<form action="https://example.test/send">'),
            'css_import': ('css', '@import "https://example.test/a.css";'),
            'protocol_relative_css': ('css', 'body { background: url(//example.test/a.png); }'),
            'css_image_set': ('css', 'body { background: image-set("https://example.test/a.png"); }'),
            'nested_js': ('nested_js', 'fetch("https://example.test/a")'),
            'mjs': ('mjs', 'fetch("https://example.test/a")'),
        }
        for label, (kind, source) in cases.items():
            with self.subTest(label=label), tempfile.TemporaryDirectory() as temp:
                root = pathlib.Path(temp)
                (root / 'assets').mkdir()
                (root / 'index.html').write_text(source if kind == 'html' else '<script src="/watane.js"></script>')
                (root / 'assets/index.js').write_text(source if kind == 'js' else 'const local = true;')
                (root / 'assets/index.css').write_text(source if kind == 'css' else 'body {}')
                if kind == 'nested_js':
                    (root / 'assets/nested').mkdir()
                    (root / 'assets/nested/remote.js').write_text(source)
                if kind == 'mjs':
                    (root / 'assets/remote.mjs').write_text(source)
                result = self.scan(root)
                self.assertNotEqual(result.returncode, 0, f'{label} escaped the scan')
                self.assertIn('remote reference', result.stderr, f'{label} failed for another reason')


if __name__ == '__main__':
    unittest.main()
