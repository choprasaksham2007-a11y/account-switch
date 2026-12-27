"""Regression tests for Windows temp aliases and release ZIP containment."""
import ctypes
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"tools"))
from github_release import unpack_checked, signed_pair, guide, EXE, DESKTOP


class ReleasePaths(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory(prefix="account-switch-windows-long-name-")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve(strict=True)
        self.zip = self.root/"fixture.zip"

    def write_zip(self, *names):
        with ZipFile(self.zip, "w") as archive:
            for name in names:
                archive.writestr(name, b"test")

    def test_valid_folder_alias(self):
        self.write_zip("extension/manifest.json", "START HERE.txt")
        (self.root/"parent").mkdir()
        # A path alias even on systems that have disabled creation of short names.
        alias = self.root/"parent"/".."
        if os.name == "nt":
            short = ctypes.create_unicode_buffer(32768)
            n = ctypes.windll.kernel32.GetShortPathNameW(str(self.root), short, len(short))
            if 0 < n < len(short) and Path(short.value) != self.root:
                alias = Path(short.value)
        output = unpack_checked(self.zip, alias/"out")
        self.assertEqual(output, self.root/"out")
        self.assertEqual((output/"extension/manifest.json").read_bytes(), b"test")

    def test_check_every_member_before_extracting(self):
        for invalid in ["../outside", "extension/../../outside", "/absolute"]:
            with self.subTest(invalid=invalid):
                self.write_zip("valid.txt", invalid)
                with self.assertRaises(ValueError):
                    unpack_checked(self.zip, self.root/"out")
                self.assertEqual(list((self.root/"out").iterdir()), [])
                self.assertFalse((self.root/"outside").exists())

    def test_signing_failures_stop_distribution(self):
        with self.assertRaises(SystemExit):
            signed_pair(self.root, "invalid thumbprint", b"fixture")
        (self.root/EXE).write_bytes(b"synthetic, not an executable")
        with self.assertRaises(SystemExit):
            signed_pair(self.root, "0"*40, b"fixture")
        if os.name == "nt":
            (self.root/DESKTOP).write_bytes(b"synthetic, not an executable")
            with self.assertRaisesRegex(SystemExit, "timestamped"):
                signed_pair(self.root, "0"*40, b"fixture")
        self.assertIn(b"unsigned",guide("repo",True,None))
        self.assertNotIn(b"unsigned",guide("repo",True,None,"0"*40))

    def test_conflicting_names(self):
        self.write_zip("extension/popup.js", "extension/./popup.js")
        with self.assertRaises(ValueError):
            unpack_checked(self.zip, self.root/"out")


if __name__ == "__main__":
    unittest.main(verbosity=2)
