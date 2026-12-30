import tempfile
import unittest
from pathlib import Path
from graphics_smoke import asset


class SourceOnlyServer(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        (self.root / 'pkg' / 'snippets').mkdir(parents=True)
        for name in ('smoke.html', 'pkg/open_unleashed_bg.wasm', 'pkg/snippets/runtime.js',
                     'pkg/other.bin', 'pkg/unrelated.js', 'index.html', 'outside.js'):
            (self.root / name).touch()

    def test_only_renderer_and_generated_code(self):
        for name in ('smoke.html', 'pkg/open_unleashed_bg.wasm', 'pkg/snippets/runtime.js'):
            with self.subTest(name=name):
                self.assertEqual(asset(self.root, '/' + name + '?v=1'), self.root / name)

    def test_no_game_root_or_other_data(self):
        for name in ('/', '/index.html', '/data/track.bin', '/pkg/other.bin', '/pkg/missing.js',
                     '/pkg/unrelated.js', '/pkg/snippets/../../outside.js', '/pkg/../outside.js', '/pkg/%2e%2e/outside.js', '/%2fpkg/../outside.js'):
            with self.subTest(name=name):
                self.assertIsNone(asset(self.root, name))

    def test_symlink_cannot_escape_code_directory(self):
        (self.root / 'pkg' / 'snippets' / 'outside.js').symlink_to(self.root / 'outside.js')
        self.assertIsNone(asset(self.root, '/pkg/snippets/outside.js'))
        (self.root / 'smoke.html').unlink()
        (self.root / 'smoke.html').symlink_to(self.root / 'outside.js')
        self.assertIsNone(asset(self.root, '/smoke.html'))
