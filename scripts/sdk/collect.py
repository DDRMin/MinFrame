"""Build and inspect an unapproved DLL without loading or installing it."""
import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile

from prepare import CACHE, HERE, PINS, digest, location, verify

sys.path.insert(0, str(HERE.parent))
from package_windows import VERIFY, audit, dumpbin, output, pe

OUT = Path("out")
FF = OUT / "subprojects/ffmpeg"
DLL = OUT / "mpv-2.dll"
ARCHIVES = set("""
libass.a libfreetype.a libfribidi.a libharfbuzz.a liblibunibreak.a libavcodec.a
libavutil.a libswresample.a libdav1d.a libzlib.a libavfilter.a libavformat.a
libswscale.a libplacebo.a liblcms2.a libavdevice.a lua51.lib shaderc_combined.lib
spirv-cross-c.lib spirv-cross-hlsl.lib spirv-cross-glsl.lib spirv-cross-core.lib
gdi32.lib ws2_32.lib user32.lib bcrypt.lib mfplat.lib mfuuid.lib ole32.lib
strmiids.lib secur32.lib ncrypt.lib crypt32.lib avrt.lib dwmapi.lib imm32.lib
pathcch.lib shcore.lib uuid.lib uxtheme.lib version.lib winmm.lib psapi.lib
oleaut32.lib shlwapi.lib opengl32.lib kernel32.lib winspool.lib shell32.lib
comdlg32.lib advapi32.lib libcmt.lib oldnames.lib libcpmt.lib libvcruntime.lib libucrt.lib
""".split())


def require_flags(paths, enabled, disabled=()):
    text = "\n".join(p.read_text() for p in paths)
    for expected, names in ((1, enabled), (0, disabled)):
        for key in names:
            values = re.findall(rf"^#define {key}\s+([01])$", text, re.M)
            if values != [str(expected)]:
                raise ValueError(f"Expected {key}={expected} in {paths}")
    return text


def configuration():
    require_flags([OUT / "config.h"],
                  ["HAVE_" + n for n in "D3D11 D3D_HWACCEL WASAPI LCMS2 SHADERC SPIRV_CROSS LIBASS LIBPLACEBO ZLIB LUA".split()],
                  ["HAVE_GPL", "HAVE_CPLUGINS", "HAVE_JAVASCRIPT"])
    require_flags([OUT / "subprojects/libplacebo/src/include/libplacebo/config.h"],
                  ["PL_HAVE_D3D11", "PL_HAVE_LCMS", "PL_HAVE_SHADERC", "PL_HAVE_DOVI"])
    require_flags([OUT / "subprojects/libass/config.h.in.in"],
                  ["CONFIG_DIRECTWRITE", "CONFIG_UNIBREAK", "CONFIG_ASM"])
    flags = ["D3D11VA", "VERSION3", "LIBDAV1D", "RUNTIME_CPUDETECT", "ZLIB",
             "H264_DECODER", "HEVC_DECODER", "LIBDAV1D_DECODER", "VP9_DECODER", "AAC_DECODER",
             "ASS_DECODER", "SUBRIP_DECODER", "MATROSKA_DEMUXER", "MOV_DEMUXER", "PNG_ENCODER",
             "FLAC_DECODER", "FLAC_ENCODER", "REMOVEGRAIN_FILTER"]
    flags += [f"{codec}_D3D11VA2_HWACCEL" for codec in ("H264", "HEVC", "AV1", "VP9")]
    ff = require_flags([FF / "config.h", FF / "config_components.h"],
                       ["ARCH_X86_64", "HAVE_X86ASM"] + ["CONFIG_" + n for n in flags],
                       ["CONFIG_GPL", "CONFIG_NONFREE", "CONFIG_LIBX264", "CONFIG_LIBX265",
                        "CONFIG_LIBFDK_AAC", "CONFIG_CODECVIEW_FILTER", "CONFIG_PERLIN_FILTER"])
    if '#define FFMPEG_LICENSE "LGPL version 3 or later"' not in ff:
        raise ValueError("Unexpected FFmpeg license")
    if digest(Path("mpv/include/mpv/client.h")) != VERIFY["PINS"]["include/mpv/client.h"]:
        raise ValueError("Client API header changed")
    for tree in (OUT, Path("sc"), Path("cross")):
        for command in json.loads((tree / "compile_commands.json").read_bytes()):
            check_flags(command["command"])


def check_flags(command):
    options = re.findall(r'(?:^|[\s"])(-m(?:arch=|cpu=|avx|sse)|/arch:)([^\s"]*)', command, re.I)
    for prefix, value in options:
        if (prefix, value) != ("-march=", "x86-64"):
            raise ValueError(f"Review ISA option {prefix}{value}")


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf8")


def check_filter_objects(symbols):
    # Both helpers in this snapshot carry GPL notices despite CONFIG_GPL=0.
    for name in ("libavfilter_qp_table.c", "libavfilter_perlin.c", "libavfilter_vf_codecview.c",
                 "libavfilter_vsrc_perlin.c", "libavfilter_x86_vf_removegrain.asm",
                 "libavcodec_x86_flac_dsp_gpl.asm"):
        if f"{name}.obj" in symbols:
            raise ValueError(f"Unexpected FFmpeg object {name}")
    if re.search(r"\bff_(qp_table_extract|perlin_init|perlin_get)\b", symbols):
        raise ValueError("Unexpected FFmpeg filter symbol")


def ffmpeg_gpl_notice(header):
    # Include wrapped C comments and NASM comment prefixes. This is a
    # conservative screen for review, not a general license classifier.
    text = re.sub(rb"\s+[;*/#]+\s+", b" ", header)
    return bool(re.search(rb"GNU\s+General\s+Public\s+License|SPDX-License-Identifier:\s*GPL-",
                          text, re.I))


def ffmpeg_inputs(sources):
    """Compare Ninja dependencies and map candidates with the verified snapshot."""
    prefix = "mpv/subprojects/ffmpeg/"
    mapped = {p[len(prefix):] for row in sources.values() for p in row.get("candidates", [])
              if p.startswith(prefix)}
    deps = subprocess.check_output(["ninja", "-C", OUT, "-t", "deps"]).decode(errors="replace")
    used = set(mapped)
    for line in deps.splitlines():
        path = line.strip().replace("\\", "/")
        if line.startswith(" ") and prefix in path:
            used.add(path.split(prefix, 1)[1])
    if not mapped or "libavcodec/avcodec.h" not in used:
        raise ValueError("Incomplete FFmpeg build dependency records")
    files = {}
    with tarfile.open(CACHE / "ffmpeg.tar.gz") as archive:
        for member in archive:
            if not member.isfile():
                continue
            name = member.name.split("/", 1)[1]
            if name not in used:
                continue
            with archive.extractfile(member) as stream:
                data = stream.read()
            if ffmpeg_gpl_notice(data[:8192]):
                raise ValueError(f"Review FFmpeg GPL notice in {name}")
            files[name] = dict(sha256=hashlib.sha256(data).hexdigest(), in_map=name in mapped)
    if used != files.keys():
        raise ValueError(f"Unmatched FFmpeg input: {sorted(used - files.keys())[:5]}")
    return files


def inventory_link():
    members = {}
    with tarfile.open(OUT / "mpv-link.tar") as link:
        for item in link:
            if item.isfile():
                if item.name in members:
                    raise ValueError(f"Duplicate linker member {item.name}")
                with link.extractfile(item) as stream:
                    members[item.name] = hashlib.file_digest(stream, "sha256").hexdigest()
    if not any(k.endswith("/response.txt") for k in members) or not any(
            k.endswith(".obj") for k in members):
        raise ValueError("Incomplete LLD reproduction archive")
    archives = [Path(p).name.lower() for p in members if p.lower().endswith((".a", ".lib"))]
    if sorted(archives) != sorted(ARCHIVES):
        raise ValueError(f"Review link inputs, including duplicates: {set(archives) ^ ARCHIVES}")
    symbols = (OUT / "mpv.map").read_text(encoding="utf8", errors="replace")
    check_filter_objects(symbols)
    for codec in ("av1", "h264", "hevc", "vp9"):
        if f"ff_{codec}_d3d11va2_hwaccel " not in symbols:
            raise ValueError(f"Missing {codec} D3D11VA2 symbol in map")
    # Check the named exclusions in the pinned upstream license texts.
    exclusions = (Path("mpv/Copyright").read_text().split("still GPL only")[1]
                  .split("None of the cases")[0])
    for name in re.findall(r"^    ((?:audio|stream|video)/\S+)\s", exclusions, re.M):
        pattern = re.escape(name.replace("/", "_")).replace(r"\*", r"\S*")
        if re.search(r"\s" + pattern + r"\.obj\b", symbols):
            raise ValueError(f"Investigate GPL source {name}")
    ff = Path("mpv/subprojects/ffmpeg/LICENSE.md").read_text().split("Should you,")[0]
    for name in re.findall(r"`([\w/]+\.(?:c|asm))`", ff):
        obj = name if "/" in name else "libavfilter/" + name
        if obj.replace("/", "_") + ".obj" in symbols:
            raise ValueError(f"Investigate FFmpeg GPL source {name}")
    return members


def map_sources():
    """Cross-reference map object labels with compiled sources, retaining ambiguity."""
    root = Path.cwd()
    candidates = defaultdict(set)
    for tree in (OUT, Path("sc"), Path("cross")):
        for item in json.loads((tree / "compile_commands.json").read_bytes()):
            obj = tree / item["output"]
            if obj.is_file():
                source = (tree / item["file"]).resolve().relative_to(root)
                candidates[obj.name].add(source.as_posix())
    # Meson custom NASM commands for dav1d are absent from compile_commands.
    ninja = (OUT / "build.ninja").read_text(encoding="utf8")
    for obj, asm in re.findall(r"^build (subprojects/dav1d/\S+\.obj): CUSTOM_COMMAND_DEP (\S+\.asm) ", ninja, re.M):
        candidates[Path(obj).name].add((OUT / asm).resolve().relative_to(root).as_posix())
    symbols = (OUT / "mpv.map").read_text(encoding="utf8", errors="replace")
    labels = set(re.findall(r"\s(\S+\.(?:o|obj))\s*$", symbols, re.M))
    groups = {}
    for label in sorted(labels):
        library, _, member = label.rpartition(":")
        if library in {"libcmt", "libcpmt", "libvcruntime", "libucrt", "uuid", "mfuuid", "strmiids"}:
            groups[label] = {"toolchain": library}
        elif library == "lua51":
            groups[label] = {"recipe": "mpv/subprojects/luajit/src/library.bat"}
        else:
            paths = candidates[member]
            if library in {"libplacebo", "libdav1d"}:
                folder = "dav1d" if library == "libdav1d" else library
                paths = {p for p in paths if f"/{folder}/" in p}
            if not paths:
                raise ValueError(f"Missing compiled source for {label}")
            groups[label] = {"candidates": sorted(paths)}
    return groups


def notices(name):
    root = Path(location(name))
    for p in sorted(root.iterdir()):
        if p.is_file() and re.match(r"^(authors|license|notice|copying|copyright)([.-]|$)", p.name, re.I):
            if p.suffix != ".cfg":
                yield p
        if p.is_dir() and p.name == "LICENSES":
            yield from sorted(q for q in p.rglob("*") if q.is_file())
    if name == "freetype":
        yield root / "docs/FTL.TXT"
    if name == "ffmpeg":
        for filename in ("jfdctfst.c", "jfdctint_template.c", "jrevdct.c"):
            yield root / "libavcodec" / filename
    if name == "libunibreak":
        yield from sorted((root / "src").glob("*.[ch]"))


def import_library(dll, dump):
    """Build a client import library for the shipped basename, without loading it."""
    exports = output(dump, "/nologo", "/exports", dll)
    names = sorted(re.findall(r"^\s*\d+\s+[A-F0-9]+\s+[A-F0-9]+\s+(mpv_\w+)\s*$", exports, re.M))
    if len(set(names)) != 54 or len(names) != 54 or "mpv_client_api_version" not in names:
        raise ValueError("Review client API exports")
    folder = OUT / ("client-" + dll.parent.name)
    folder.mkdir()
    definition = folder / "mpv.def"
    definition.write_text(f"LIBRARY {dll.name}\nEXPORTS\n" + "\n".join(names) + "\n", encoding="ascii")
    probe = folder / "client.c"
    probe.write_text("#include <mpv/client.h>\nint main(void) { return "
                     "mpv_client_api_version() != MPV_CLIENT_API_VERSION; }\n", encoding="ascii")
    lib = dump.with_name("lib.exe")
    cl = dump.with_name("cl.exe")
    with (folder / "client.log").open("xb") as log:
        for tool in (lib, cl, dump):
            log.write(f"{digest(tool)}  {tool}\n".encode())
        log.flush()
        for command in ([lib, "/nologo", "/def:mpv.def", "/machine:x64", "/out:mpv.lib"],
                        [cl, "/nologo", "/MT", "/I../../mpv/include", "client.c", "mpv.lib"]):
            subprocess.run(command, cwd=folder, stdout=log, stderr=subprocess.STDOUT, check=True)
        pe(folder / "client.exe")
        imports = output(dump, "/nologo", "/imports", folder / "client.exe")
        log.write(imports.encode())
        if not re.search(r"^\s*libmpv-2\.dll\s*$", imports, re.M) or "mpv_client_api_version" not in imports:
            raise ValueError("Wrong client import library")
    return folder


def redact_paths(data, checkout, home):
    """Replace local roots in text evidence only, retaining original private logs."""
    for root, label in ((checkout, b"CHECKOUT"), (home, b"PROFILE")):
        path = str(root).replace("\\", "/").encode()
        for value in (path, path.replace(b"/", b"\\"), path.replace(b"/", b"\\\\"),
                      path.replace(b":", b"$:"), path.replace(b":", b"")):
            data = re.sub(re.escape(value), label, data, flags=re.I)
    return data


def source_bundle(dest, sdk_hash, client):
    """Retain the original archives and the exact build glue. No CRT objects."""
    files = {}
    with zipfile.ZipFile(dest / "libmpv-source.zip", "x", zipfile.ZIP_DEFLATED) as archive:
        def add(path, name):
            if name in files:
                raise ValueError(name)
            if name.startswith("evidence/"):
                data = redact_paths(path.read_bytes(), HERE.parents[1], Path.home())
                files[name] = hashlib.sha256(data).hexdigest()
                archive.writestr(name, data)
            else:
                files[name] = digest(path)
                archive.write(path, name)

        for name in PINS:
            add(CACHE / (name + ".tar.gz"), "sources/" + name + ".tar.gz")
            for path in notices(name):
                rel = path.relative_to(location(name)).as_posix()
                add(path, f"licenses/{name}/{rel}")
        for path in [*(HERE / name for name in (
                     "BUILD.md", "NOTICES.md", "RELINK.md", "collect.py", "configure.py", "env.ps1",
                     "isolated.ini", "lua.ps1", "prepare.py", "relink.py", "shaders.ps1", "sources.json")),
                     HERE.parent / "build-sdk.ps1",
                     HERE.parent / "download-sdk-tools.ps1", HERE.parent / "package_windows.py",
                     HERE.parent / "verify-engine.py", HERE.parent / "check-x64.ps1"]:
            add(path, "build/scripts/" + path.relative_to(HERE.parent).as_posix())
        for name in ("Cargo.toml", "crates/mpv-backend/src/ffi.rs", "LICENSE"):
            add(HERE.parents[1] / name, "build/" + name)
        for name in ("client.c", "mpv.def", "client.log"):
            add(client / name, "evidence/client/" + name)
        for name in ("tools.log", "configure.log", "shaders.log", "lua.log", "build.log",
                     "mpv/subprojects/luajit/src/library.bat", "out/mpv-2.dll.rsp",
                     "mpv/meson.build", "shaderc/third_party/CMakeLists.txt",
                     "out/config.h", "out/subprojects/ffmpeg/config.h",
                     "out/subprojects/ffmpeg/config_components.h", "out/compile_commands.json",
                     "out/meson-logs/meson-log.txt", "out/build.ninja", "out/mpv.map",
                     "sc/compile_commands.json", "cross/compile_commands.json"):
            add(Path(name), "evidence/" + name)
        for path in sorted(Path("iterations").glob("*.log")):
            add(path, "evidence/" + path.as_posix())
        for name in ("sbom.cdx.json", "link-inputs.json", "map-sources.json", "ffmpeg-inputs.json",
                     "sdk-audit.json"):
            add(dest / name, "evidence/" + name)
        for name in ("BUILD.md", "RELINK.md", "NOTICES.md"):
            archive.write(HERE / name, name)
        warning = b"Private candidate. Review and relinking pending. Do not distribute."
        archive.writestr("INCOMPLETE.txt", warning)
        files["INCOMPLETE.txt"] = hashlib.sha256(warning).hexdigest()
        archive.writestr("SOURCES.json", json.dumps(dict(files=files, sdk_sha256=sdk_hash,
                                                         inputs=PINS, status="blocked"), indent=2))


def collect(dest):
    verify(CACHE)
    configuration()
    links = inventory_link()
    dest.mkdir()
    dll = dest / "libmpv-2.dll"
    shutil.copyfile(DLL, dll)
    dump = dumpbin()
    info = audit(dll, dump)
    client = import_library(dll, dump)
    write_json(dest / "link-inputs.json", links)
    sources = map_sources()
    write_json(dest / "map-sources.json", sources)
    write_json(dest / "ffmpeg-inputs.json", ffmpeg_inputs(sources))
    components = [dict(type="library", name=k, version=v["revision"],
                       scope="excluded" if k in ("jinja", "markupsafe") else "required",
                       hashes=[dict(alg="SHA-256", content=v["sha256"])],
                       externalReferences=[dict(type="distribution", url=v["url"])])
                  for k, v in PINS.items()]
    write_json(dest / "sbom.cdx.json", dict(bomFormat="CycloneDX", specVersion="1.6",
                                            version=1, components=components))
    sdk = dest / "libmpv.zip"
    with zipfile.ZipFile(sdk, "x", zipfile.ZIP_DEFLATED) as z:
        z.write(dll, dll.name)
        z.write(client / "mpv.lib", "lib/mpv.lib")
        z.write("mpv/LICENSE.LGPL", "LICENSE.LGPL")
        for h in sorted(Path("mpv/include/mpv").glob("*.h")):
            z.write(h, "include/mpv/" + h.name)
        z.writestr("build-details.md", "# Private candidate, redistribution blocked\n\n" +
                   (OUT / "config.h").read_text())
    with zipfile.ZipFile(sdk) as z:
        members = {n: hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist()}
    write_json(dest / "sdk-audit.json", dict(status="blocked", sdk_sha256=digest(sdk),
               members=members, image=info, sources=PINS, map_sha256=digest(OUT / "mpv.map"),
               lld_repro_sha256=digest(OUT / "mpv-link.tar")))
    source_bundle(dest, digest(sdk), client)
    with zipfile.ZipFile(dest / "libmpv-source.zip") as z:
        pins = json.loads(z.read("SOURCES.json"))["files"]
        docs = {"BUILD.md", "NOTICES.md", "RELINK.md", "SOURCES.json"}
        if (len(set(n.casefold() for n in z.namelist())) != len(z.namelist()) or
                set(z.namelist()) != set(pins) | docs):
            raise ValueError("Unexpected or duplicate source member")
        for name, pin in pins.items():
            with z.open(name) as f:
                if hashlib.file_digest(f, "sha256").hexdigest() != pin:
                    raise ValueError(f"Source member changed: {name}")
    sums = "".join(f"{digest(p)}  {p.name}\n" for p in sorted(dest.iterdir()))
    (dest / "SHA256SUMS.txt").write_bytes(sums.encode("ascii"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--jobs", type=int, default=6)
    args = parser.parse_args()
    if args.build:
        configuration()
        with open("build.log", "xb") as log:
            subprocess.run(["ninja", "-C", "out", "-d", "keeprsp", "-j", str(args.jobs),
                            "-v", DLL.name], stdout=log, stderr=subprocess.STDOUT, check=True)
    collect(Path("private"))
