"""Offline tests of the private SDK boundary. Never load a native library."""
import hashlib
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

import package_windows as package

sys.path.insert(0, str(Path(__file__).parent / "sdk"))
import collect
import prepare


class CandidateTests(TestCase):
    def test_inputs_are_pinned(self):
        for name, pin in prepare.PINS.items():
            with self.subTest(name):
                self.assertRegex(pin["revision"], "^[0-9a-f]{40}$")
                self.assertRegex(pin["sha256"], "^[0-9a-f]{64}$")
                self.assertTrue(pin["url"].startswith("https://"))
                self.assertIn(pin["revision"], pin["url"])
                self.assertFalse(Path(prepare.location(name)).is_absolute())
        self.assertIn("luajit", prepare.PINS)

    def test_checksum_checked_before_unpacking(self):
        with TemporaryDirectory() as tmp:
            (Path(tmp) / "mpv.tar.gz").write_bytes(b"tampered")
            with self.assertRaisesRegex(ValueError, "Wrong source digest"):
                prepare.verify(Path(tmp))
            with patch.object(prepare, "PINS", {"mpv": dict(sha256=hashlib.sha256(b"tampered").hexdigest())}):
                with self.assertRaises(prepare.tarfile.ReadError):
                    prepare.verify(Path(tmp))

    def test_missing_or_ambiguous_macros_fail(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "config.h"
            for text in ["", "#define VIDEO 0", "#define VIDEO 1\n#define VIDEO 0",
                         "#define VIDEO 1\n#define NONFREE 1", "#define VIDEO 1"]:
                path.write_text(text)
                with self.assertRaises(ValueError):
                    collect.require_flags([path], ["VIDEO"], ["NONFREE"])
            path.write_text("#define VIDEO 1\n#define NONFREE 0\n")
            collect.require_flags([path], ["VIDEO"], ["NONFREE"])

    def test_architecture(self):
        collect.check_flags('clang "-march=x86-64"')
        for flag in ["-march=native", "-march=x86-64-v3", "-mavx2", "-msse4.2", "/arch:AVX512"]:
            with self.assertRaises(ValueError):
                collect.check_flags("clang " + flag)

    def test_non_gpl_configuration_still_checks_actual_link(self):
        collect.check_filter_objects("libavfilter:libavfilter_vf_removegrain.c.obj")
        for symbol in ("ff_qp_table_extract", "ff_perlin_get", "ff_perlin_init",
                       "libavfilter:libavfilter_perlin.c.obj", "libavfilter_qp_table.c.obj",
                       "libavfilter_x86_vf_removegrain.asm.obj", "libavcodec_x86_flac_dsp_gpl.asm.obj"):
            with self.subTest(symbol), self.assertRaisesRegex(ValueError, "Unexpected FFmpeg"):
                collect.check_filter_objects(symbol)

    def test_notice_screen(self):
        for header in (b"GNU General Public License", b"GNU General Public\n * License",
                       b"GNU General\n; Public License", b"SPDX-License-Identifier: GPL-2.0-or-later"):
            self.assertTrue(collect.ffmpeg_gpl_notice(header))
        self.assertFalse(collect.ffmpeg_gpl_notice(b"GNU Lesser General Public License"))
        self.assertFalse(collect.ffmpeg_gpl_notice(b"SPDX-License-Identifier: LGPL-3.0-or-later"))

    def test_evidence_paths(self):
        data = (rb'D:\work\checkout\out D:\\work\\checkout\\out D$:/work/checkout/out '
                rb'mpv-link/D/work/checkout/out C:/Users/test/bin')
        clean = collect.redact_paths(data, "D:/work/checkout", "C:/Users/test")
        self.assertEqual(clean.count(b"CHECKOUT"), 4)
        self.assertIn(b"PROFILE/bin", clean)
        self.assertNotIn(b"work", clean)
        self.assertNotIn(b"Users", clean)

    def test_library_import_scope(self):
        with patch.object(package, "pe"), patch.object(package, "output") as out:
            out.return_value = "    api-ms-win-shcore-scaling-l1-1-2.dll\n"
            with self.assertRaisesRegex(ValueError, "Unreviewed dependency"):
                package.audit(Path("dummy.dll"), "dumpbin")

    def test_client_library_rejects_changed_export_set(self):
        with patch.object(collect, "output", return_value="1 0 00001234 mpv_client_api_version\n"):
            with self.assertRaisesRegex(ValueError, "Review client API exports"):
                collect.import_library(Path("libmpv-2.dll"), Path("dumpbin.exe"))

    def test_client_library_rejects_original_meson_name(self):
        exports = "1 0 00001234 mpv_client_api_version\n" + "".join(
            f"{i} 1 00001235 mpv_test_{i}\n" for i in range(2, 55))
        imports = "    mpv-2.dll\n    1 mpv_client_api_version\n"
        with TemporaryDirectory() as tmp, patch.object(collect, "OUT", Path(tmp)), \
                patch.object(collect, "output", side_effect=[exports, imports]), \
                patch.object(collect, "digest"), patch.object(collect, "pe"), \
                patch.object(collect.subprocess, "run"):
            with self.assertRaisesRegex(ValueError, "Wrong client import library"):
                collect.import_library(Path("private/libmpv-2.dll"), Path("dumpbin.exe"))
            definition = (Path(tmp) / "client-private/mpv.def").read_text()
            self.assertTrue(definition.startswith("LIBRARY libmpv-2.dll\nEXPORTS\n"))

    def test_manual_check_has_no_publish_path(self):
        data = (package.ROOT / ".github/workflows/sdk-check.yml").read_text()
        self.assertIn("on: workflow_dispatch", data)
        self.assertIn("contents: read", data)
        for text in ("write", "upload-artifact", "gh release", "windows-release", "release-windows.yml"):
            self.assertNotIn(text, data)
        release = (package.ROOT / ".github/workflows/release-windows.yml").read_text()
        self.assertNotIn("build-sdk", release)
        self.assertIn("can_admins_bypass", release)
        self.assertIn("MINFRAME_SDK_URL", release)
