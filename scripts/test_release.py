"""No installs, registry operations, network or release writes."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch
import package_windows as package
import release_guard as guard
import winget


class ReleaseTests(TestCase):
    def test_missing_review_blocks(self):
        with TemporaryDirectory() as tmp, patch.object(guard, "ASSETS", Path(tmp)):
            with self.assertRaisesRegex(SystemExit, "Redistribution blocked"):
                guard.approve()

    def test_tag_mismatch_blocks_before_git(self):
        with patch.dict("os.environ", GITHUB_REPOSITORY="DDRMin/MinFrame",
                        GITHUB_REF_TYPE="tag", GITHUB_REF_NAME="v9.9.9-wrong"):
            with self.assertRaisesRegex(SystemExit, "Tag must equal"):
                guard.source()

    def test_download_requires_pinned_input(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "unknown.zip"
            with self.assertRaisesRegex(ValueError, "HTTPS"):
                package.obtain(path, "file:///unknown", "0"*64, True)
            path.write_bytes(b"untrusted")
            with self.assertRaisesRegex(ValueError, "Unreviewed"):
                package.obtain(path, "https://example.invalid", "0"*64, True)

    def test_version_and_install_hash(self):
        with TemporaryDirectory() as tmp, patch("winget.subprocess.run") as validator:
            installer = Path(tmp) / "MinFrame-1.0.0-windows-x64-setup.exe"
            installer.write_bytes(b"fixture")
            out = winget.generate("1.0.0", installer, Path(tmp), "test")
            validator.assert_called_once()
            self.assertEqual(len(list(out.glob("*.yaml"))), 3)
            manifest = (out / "DDRMin.MinFrame.installer.yaml").read_text()
            self.assertIn(package.digest(installer).upper(), manifest)
            self.assertIn(f"/v1.0.0/{installer.name}", manifest)
            with self.assertRaises(ValueError):
                winget.generate("../escape", installer, Path(tmp), "test")
