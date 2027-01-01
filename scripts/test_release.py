"""No installs, registry operations, network or release writes."""
import hashlib
import json
from pathlib import Path
import zipfile
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch
import package_windows as package
import release_guard as guard
import winget
import stage_sdk_release as staging


class ReleaseTests(TestCase):
    def test_owner_skip_is_limited_to_the_reviewed_first_beta(self):
        record = dict(reviewer="DDRMin", offline_vm="skipped", physical_hdr="skipped",
                      local_install_and_upgrade=True, redistribution=True, playback=True,
                      source_and_relinking=True, isa_baseline=True)
        with patch.object(guard, "VERSION", "0.1.1-beta.1"), \
                patch.dict(guard.VERIFY["PINS"], {"libmpv-2.dll": guard.BETA_DLL}):
            with patch("builtins.print") as report:
                guard.check_qualification(record, guard.BETA_NOTICE)
                report.assert_called_once_with(guard.BETA_NOTICE)
            for key in record:
                with self.subTest(key), self.assertRaises(SystemExit):
                    guard.check_qualification({**record, key: False}, guard.BETA_NOTICE)
            with self.assertRaises(SystemExit):
                guard.check_qualification(record, "")
            with patch.dict(guard.VERIFY["PINS"], {"libmpv-2.dll": "other"}), self.assertRaises(SystemExit):
                guard.check_qualification(record, guard.BETA_NOTICE)
            for version in ("0.1.1", "0.1.1-dev", "0.1.1-beta.2", "0.2.0-beta.1"):
                with patch.object(guard, "VERSION", version), self.assertRaises(SystemExit):
                    guard.check_qualification(record, guard.BETA_NOTICE)
        guard.check_qualification({**record, "offline_vm": True}, "")

    def test_missing_review_blocks(self):
        with TemporaryDirectory() as tmp, patch.object(guard, "ASSETS", Path(tmp)):
            with self.assertRaisesRegex(SystemExit, "Redistribution blocked"):
                guard.approve()

    def test_incomplete_sdk_blocks_even_with_a_matching_hash(self):
        with TemporaryDirectory() as tmp, patch.object(guard, "ASSETS", Path(tmp)):
            (Path(tmp) / "sdk-audit.json").write_text(json.dumps(
                {"status": "blocked", "sdk_sha256": package.VERIFY["ARCHIVE"]}))
            with self.assertRaisesRegex(SystemExit, "SDK redistribution blocked"):
                guard.sdk_review()

    def test_unprotected_tag_blocks_before_git(self):
        with patch.dict("os.environ", GITHUB_REPOSITORY="DDRMin/MinFrame", GITHUB_REF_TYPE="tag",
                        GITHUB_REF_NAME="v" + package.VERSION, GITHUB_REF_PROTECTED="false", GITHUB_SHA="abc"):
            with self.assertRaisesRegex(SystemExit, "protected tag"):
                guard.source()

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

    def test_invalid_mirror_before_network(self):
        with TemporaryDirectory() as tmp, patch.dict("os.environ", GITHUB_ACTIONS="true",
                MINFRAME_SDK_URL="https://example.invalid/libmpv.zip"):
            with patch.object(package, "obtain") as get:
                with self.assertRaisesRegex(ValueError, "MINFRAME_SDK_URL"):
                    package.prepare(Path(tmp), True)
                get.assert_not_called()

    def test_license_tree_changes_require_review(self):
        with TemporaryDirectory() as tmp, patch.object(guard, "ROOT", Path(tmp)):
            folder = Path(tmp) / "LICENSES"
            folder.mkdir()
            (folder / "NOTICE").write_text("one")
            pin = guard.notice_digest()
            (folder / "NOTICE").write_text("two")
            self.assertNotEqual(guard.notice_digest(), pin)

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

    def test_dry_run_is_main_only_and_exact(self):
        with patch.dict("os.environ", GITHUB_REPOSITORY="DDRMin/MinFrame", GITHUB_REF_TYPE="branch",
                        GITHUB_EVENT_NAME="workflow_dispatch", GITHUB_REF_NAME="main", GITHUB_SHA="abc"):
            with self.assertRaisesRegex(SystemExit, "Tag must equal"):
                guard.source("v9.9.9-wrong")
            with self.assertRaisesRegex(SystemExit, "release tag"):
                guard.source()
            with patch("release_guard.output", side_effect=["abc", "abc", ""]), patch("subprocess.run"):
                guard.source("v" + package.VERSION)
            with patch.dict("os.environ", GITHUB_REF_NAME="other"):
                with self.assertRaisesRegex(SystemExit, "dispatch on main"):
                    guard.source("v" + package.VERSION)
            with patch.dict("os.environ", GITHUB_EVENT_NAME="push"):
                with self.assertRaisesRegex(SystemExit, "dispatch on main"):
                    guard.source("v" + package.VERSION)

    def test_no_stage_before_review(self):
        with TemporaryDirectory() as tmp, patch.object(staging, "BACKUP", Path(tmp)):
            with patch.object(guard, "sdk_review", side_effect=SystemExit("blocked")):
                with self.assertRaisesRegex(SystemExit, "blocked"):
                    staging.stage()
            self.assertFalse(list(Path(tmp).iterdir()))

    def test_reviewed_source_needs_real_hashed_payloads(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "libmpv-source.zip"

            def verify(files, corrupt=False):
                pins = {k: hashlib.sha256(v).hexdigest() for k, v in files.items()}
                record = dict(sdk_sha256=package.VERIFY["ARCHIVE"], files=pins)
                with zipfile.ZipFile(path, "w") as z:
                    for name in guard.SOURCE_DOCS:
                        z.writestr(name, json.dumps(record) if name == "SOURCES.json" else "fixture")
                    for name, data in files.items():
                        z.writestr(name, b"changed" if corrupt else data)
                with patch.object(guard, "sdk_review", return_value=package.digest(path)):
                    guard.check_native_source(path)

            payload = {"sources/test": b"source", "licenses/test": b"license", "build/test": b"script"}
            verify(payload)
            with self.assertRaisesRegex(SystemExit, "Missing native payload"):
                verify({})
            with self.assertRaisesRegex(SystemExit, "Wrong native payload"):
                verify(payload, True)
            for name in ("INCOMPLETE.txt", "docs/incomplete.txt", "../other", "BUILD.MD", "C:/file"):
                with self.subTest(name=name), self.assertRaisesRegex(SystemExit, "Unsafe"):
                    verify({**payload, name: b"test"})

    def test_private_stage_has_only_reviewed_files_and_sums(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "libmpv.zip").write_bytes(b"fixture")
            (root / "sdk-audit.json").write_text("{}")
            with zipfile.ZipFile(root / "libmpv-source.zip", "w") as z:
                for name in guard.SOURCE_DOCS:
                    z.writestr(name, "fixture")
            with patch.object(staging, "BACKUP", root), patch.object(staging, "ASSETS", root), \
                    patch.object(staging, "check_sdk") as check, patch("builtins.print"):
                staging.stage()
                self.assertEqual(check.call_count, 2)
                with self.assertRaisesRegex(SystemExit, "Preserve"):
                    staging.stage()
            folder = root / "release"
            sums = (folder / "SHA256SUMS.txt").read_text().splitlines()
            self.assertEqual(len(sums), 7)
            for line in sums:
                pin, name = line.split("  ")
                self.assertEqual(pin, package.digest(folder / name))

    def test_ci_cannot_fetch_unapproved_sdk_even_at_expected_url(self):
        with TemporaryDirectory() as tmp, patch.dict("os.environ", GITHUB_ACTIONS="true",
                MINFRAME_SDK_URL=package.SDK_URL):
            with patch.object(guard, "sdk_review", side_effect=SystemExit("blocked")), patch.object(package, "obtain") as get:
                with self.assertRaisesRegex(SystemExit, "blocked"):
                    package.prepare(Path(tmp), True)
                get.assert_not_called()
