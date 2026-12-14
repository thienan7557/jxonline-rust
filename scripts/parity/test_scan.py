#!/usr/bin/env python3
"""Guard tests for scripts/parity/scan.py using a fake temp server1 tree."""
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import scan


class Server1GuardTest(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="scan-guard-")
        os.makedirs(os.path.join(self.root, "script"))
        os.makedirs(os.path.join(self.root, "settings"))
        with open(os.path.join(self.root, "script", "ok.lua"), "wb") as f:
            f.write(b"print('ok')\n")
        with open(os.path.join(self.root, "script", "accounts.txt"), "wb") as f:
            f.write(b"fake-secret\n")
        with open(os.path.join(self.root, "accounts.txt"), "wb") as f:
            f.write(b"fake-root-secret\n")
        self.s1 = scan.Server1(self.root)

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def _symlink(self, target, link):
        try:
            os.symlink(target, link)
        except (OSError, NotImplementedError) as exc:
            self.skipTest("cannot create symlink: %s" % exc)

    def test_reads_file_inside_script_tree(self):
        self.assertEqual(self.s1.read("script/ok.lua"), b"print('ok')\n")

    def test_rejects_dotdot_component(self):
        with self.assertRaises(RuntimeError):
            self.s1.read("script/../accounts.txt")

    def test_rejects_symlink_escaping_script_tree(self):
        self._symlink(os.path.join("..", "accounts.txt"), os.path.join(self.root, "script", "evil.lua"))
        with self.assertRaises(RuntimeError):
            self.s1.read("script/evil.lua")

    def test_rejects_blocklisted_real_path_via_symlink_inside_tree(self):
        self._symlink("accounts.txt", os.path.join(self.root, "script", "alias.lua"))
        with self.assertRaises(RuntimeError):
            self.s1.read("script/alias.lua")

    def test_rejects_symlink_escaping_settings_tree(self):
        self._symlink(os.path.join("..", "accounts.txt"), os.path.join(self.root, "settings", "evil.ini"))
        with self.assertRaises(RuntimeError):
            self.s1.read("settings/evil.ini")

    def test_rejects_client_path_escaping_root(self):
        with self.assertRaises(RuntimeError):
            scan.contained_real(self.root, "data/../../accounts.txt")


if __name__ == "__main__":
    unittest.main()
