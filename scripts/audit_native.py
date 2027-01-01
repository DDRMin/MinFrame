"""Recreate the partial, private source kit from the preserved upstream evidence.

Never executes code from an archive. Matching build inputs are not a link map.
"""
from collections import Counter
import hashlib
import io
import json
from pathlib import Path
import re
import tarfile
import tomllib
import zipfile
from license_audit import BACKUP, LICENSES, crates
from package_windows import ASSETS, VERIFY, checked, digest

EVIDENCE = BACKUP / "evidence"
REPORT = ASSETS / "sdk-reference-audit.json"
REFERENCE_ARCHIVE = "a59064a3426502267a8da1e02f70b9f1b87fd57497a18de928dd367e9edd4194"
NOTICES = LICENSES / "native"

# Triage leads only. Multiple licenses, exceptions and bundled code require file review.
LEADS = {
    "LGPL-3.0-or-later (DLL labels)": "libavcodec libavdevice libavfilter libavformat libavutil libswresample libswscale",
    "LGPL-3.0, verify later-version option": "aribb24",
    "MPL/GPL/LGPL options, inspect files": "uchardet",
    "LGPL family, verify version and exceptions": "fribidi lame libbluray libgme libplacebo libssh libudfread soxr twolame udfread vapoursynth",
    "LGPLv3+ or GPLv2+": "gmp",
    "MPL-2.0": "subrandr libzmq srt haisrt",
    "FTL or GPL, check optional modules": "freetype2",
    "Apache-2.0 family, inspect exceptions": "OpenCL SPIRV-Headers libcrypto libssl openssl opencore-amrnb opencore-amrwb shaderc shaderc_combined spirv-cross-c spirv-cross-c-shared vulkan tfpsacrypto mbedcrypto",
    "BSD family, verify patents and extra notices": "aom dav1d kvazaar libarchive libjxl libjxl_cms libjxl_threads libopenjp2 libopenmpt librist libsharpyuv libwebp libwebpmux oapv ogg openh264 opus samplerate theoradec theoraenc uavs3d vorbis vorbisenc vorbisfile vpx",
    "BSD-2-Clause-Patent": "libvmaf",
    "MIT": "libaribcaption",
    "MIT plus FFmpeg LGPL portions": "libchromaprint",
    "BSD-3-Clause-Clear, additional terms review": "lcevc_dec libvvenc SvtAv1Enc",
    "MIT family or similar permissive terms": "libva libva-win32 ffnvcodec fontconfig harfbuzz lcms2 libass libbrotlicommon libbrotlidec libbrotlienc libcurl libnghttp2 libnghttp3 libngtcp2 libngtcp2_crypto_ossl libpsl libsixel libxml-2.0 luajit vpl",
    "ISC family": "lilv-0 lv2 serd-0 sord-0 sratom-0 zix-0",
    "libpng": "libpng libpng18",
    "Zlib family": "sdl2 zlib",
    "Zlib-style, Unicode data and other files to review": "libunibreak",
    "0BSD and/or public domain, inspect files": "liblzma",
    "BSD or GPL, verify selection": "libzstd",
    "Apache-2.0 or BSD, inspect files": "libhwy",
    "WTFPL, verify exceptions": "zimg",
}
INDEX = {name: license for license, names in LEADS.items() for name in names.split()}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def notice(name, data):
    path = NOTICES / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def sdk():
    with zipfile.ZipFile(checked(BACKUP / "libmpv.zip", REFERENCE_ARCHIVE)) as z:
        entries = {name: sha(z.read(name)) for name in z.namelist()}
        for name in entries:
            if name.endswith(".h"):
                notice("mpv/" + Path(name).name + ".txt", z.read(name).split(b"*/", 1)[0] + b"*/\n")
        details = z.read("build-details.md").decode()
        dll = z.read(VERIFY["DLL"])
    rows = [list(map(str.strip, line.strip("|").split("|"))) for line in details.splitlines()
            if line.startswith("| ")]
    commits = {r[1]: r[3] for r in rows if re.fullmatch("[0-9a-f]{40}", r[1])}
    pins = {Path(r[0]).name: r[1] for r in rows if re.fullmatch("[0-9a-f]{64}", r[1])}
    pkgs = {}
    for line in details.split("### Packages")[1].split("```")[1].strip().splitlines():
        name, version = line.split(maxsplit=1)
        pkgs[name] = dict(version=version, candidate=INDEX.get(name, "unknown"))
    data = dict(status="blocked", sdk_sha256=REFERENCE_ARCHIVE, members=entries,
                checkouts=commits, archive_pins=pins, build_inputs_only=pkgs)
    for project, pattern in [("mpv", rb"-Dbuildtype=release [ -~]+"),
                             ("ffmpeg", rb"--prefix=/opt/ffbuild --pkg-config[ -~]+")]:
        config, = set(re.findall(pattern, dll))
        data[project + "_configuration"] = config.decode()
    data["dll_license_strings"] = sorted(x.decode() for x in set(re.findall(
        rb"lib(?:av|sw)\w+ license: LGPL version 3 or later", dll)))
    return data, dll, details


def image(data, dll, details, kit):
    index = checked(EVIDENCE / "container.json", re.search(r"@sha256:([a-f0-9]{64})", details)[1])
    image_id = json.loads(index.read_bytes())["manifests"][0]["digest"].split(":")[1]
    manifest = checked(EVIDENCE / "amd64.json", image_id)
    image = json.loads(manifest.read_bytes())
    config = checked(EVIDENCE / "oci-config.json", image["config"]["digest"].split(":")[1])
    for p in (index, manifest, config):
        kit.write(p, "oci/" + p.name)
    data["oci_index"] = digest(index)
    data["amd64_manifest"] = image_id
    strings = set(re.findall(rb"[ -~]{32,}", dll))
    libraries, observed, frequency = {}, {}, Counter()
    for layer in image["layers"]:
        pin = layer["digest"].split(":")[1]
        if pin[:8] not in {"5b264dbb", "6853dfc6", "3b37959d"}:
            continue
        with tarfile.open(checked(EVIDENCE / (pin[:8] + ".tar.gz"), pin)) as t:
            for m in t:
                if not m.isfile():
                    continue
                if m.name.startswith("opt/ffbuild/share/java/") and m.name.endswith(".jar"):
                    name = Path(m.name).name
                    if sha(t.extractfile(m).read()) != data["members"].get(name):
                        raise ValueError(f"Unmatched Java archive {name}")
                    data.setdefault("jar_matches_in_verified_prefix", []).append(name)
                elif m.name.endswith(".a"):
                    blob = t.extractfile(m).read()
                    hits = set(re.findall(rb"[ -~]{32,}", blob)) & strings
                    name = Path(m.name).name
                    observed[name] = hits
                    frequency.update(hits)
                    libraries[name] = dict(sha256=sha(blob), common_strings_32=len(hits))
                elif m.name in ("cross.meson", "toolchain.cmake") or m.name.endswith(".pc"):
                    kit.writestr("oci/" + m.name, t.extractfile(m).read())
                elif re.search(r"/(license|copying|notice)", m.name, re.I):
                    notice("ffbuild/" + "/".join(m.name.split("/")[-2:]), t.extractfile(m).read())
    for name, hits in observed.items():
        libraries[name]["unique_within_prefix"] = sum(frequency[h] == 1 for h in hits)
    data["static_archives_in_prefix_not_proof_of_linkage"] = libraries


def producer_logs(data, kit):
    # Keep raw logs private. Parse only selected fields from the preserved bytes.
    jobs = {
        "161172173701": "ad063322c615861fec0fd90b2b8a213be7aa50cf09c2794994442f60d362fe48",
        "161145535831": "55df53bab183c08b5ffaafd9c646b57ab23654f5dbc485258ca1ed64062b5005",
        "161120683861": "edb037474b825f68dc364fc21622bfe4dff998fb34a82c285d1f3115cec1ed91",
    }
    logs = {}
    for job, pin in jobs.items():
        raw = checked(EVIDENCE / (job + ".txt"), pin).read_text(encoding="utf8")
        logs[job] = re.sub(r"(?m)^\d{4}-\d\d-\d\dT[\d:.]+Z ", "", raw)
    mpv = logs.pop("161172173701")
    if ("SHA256 digest of uploaded artifact is " + data["sdk_sha256"] not in mpv or
            "Digest: sha256:" + data["oci_index"] not in mpv or "Linking target libmpv-2.dll" not in mpv):
        raise ValueError("Missing producer identity")
    recipes = {}
    for job, log in logs.items():
        revision = re.search(r'"github_workflow_sha": "([a-f0-9]{40})"', log)[1]
        if '"containerimage.digest": "sha256:' + data["amd64_manifest"] + '"' not in log:
            raise ValueError(f"Wrong FFmpeg-Builds manifest for {job}")
        recipe = BACKUP / "sources" / f"FFmpeg-Builds-{revision[:7]}.tar.gz"
        stages = sorted(set(re.findall(r"RUN --mount=src=(scripts.d/[^,]+)", log)))
        with tarfile.open(recipe) as archive:
            if archive.pax_headers["comment"] != revision:
                raise ValueError("Recipe mismatch")
            paths = {m.name.split("/", 1)[-1] for m in archive if m.isfile()}
            if not set(stages).issubset(paths):
                raise ValueError("Missing build stage")
        recipes[job] = dict(revision=revision, sha256=digest(recipe), stages=stages)
        kit.write(recipe, "recipes/" + recipe.name, compress_type=zipfile.ZIP_STORED)
        if any(x["commit"] not in log for x in data["candidate_only_32b91ae_not_attested"].values()):
            raise ValueError("Recipe reference missing from log")

    def table(heading):
        return sorted(mpv.split(heading + ":\n", 1)[1].split("\n\n", 1)[0].split())

    sub = mpv.split("##[group]Building subrandr")[1].split("##[group]Building cppwinrt")[0]
    compiled = {f"{name}-{version}" for name, version in re.findall(r"Compiling ([\w-]+) v([\w.+-]+)", sub)}
    locked = {x["crate"] for x in data["subrandr_lock_inputs"]}
    data["producer_logs"] = dict(
        job_sha256=jobs, image_recipes=recipes,
        mpv_objects=sorted(re.findall(r"Compiling C(?:\+\+)? object libmpv-2\.dll\.p/([\w.+-]+)", mpv)),
        mpv_features=re.search(r"Message: List of enabled features: (.+)", mpv)[1].split(),
        ffmpeg_external=table("External libraries"),
        ffmpeg_hw=table("External libraries providing hardware acceleration"),
        subrandr_registry_compiled=sorted(compiled & locked),
        subrandr_other_compiled=sorted(compiled - locked),
    )


def supplemental_inputs(data):
    # Preserve alternate branches and build-only inputs separately from the binary claim.
    directory = BACKUP / "recovery"
    records = {}
    for receipt in sorted(directory.glob("*.json")):
        name = receipt.stem
        record = json.loads(receipt.read_bytes())
        archive = checked(receipt.with_suffix(".tar.gz"), record["sha256"])
        texts = []
        with tarfile.open(archive) as t:
            if t.pax_headers.get("comment") != record["revision"]:
                raise ValueError(f"Wrong additional input {name}")
            for m in t:
                if not m.isfile():
                    continue
                rel = m.name.removeprefix(name + "/")
                if not re.fullmatch(r"(?i)(?:LICEN[CS]ES/)?(?:licen[cs]e|copying|notice|patents|copyright)[^/]*"
                                    r"|LICENSES/[\w.-]+\.txt", rel):
                    continue
                if ".." in rel or "\\" in rel or ":" in rel or m.size > 300000:
                    raise ValueError("Unexpected notice path or size")
                notice(f"candidate/{name}/{rel}.txt", t.extractfile(m).read())
                texts.append(rel)
        record["notice_inputs"] = texts
        records[name] = record
    lame = directory / "lame-svn-7175.zip"
    if lame.exists():
        with zipfile.ZipFile(lame) as z:
            if z.testzip() or "lame/libmp3lame/lame.c" not in z.namelist():
                raise ValueError("Damaged LAME snapshot")
            notice("candidate/lame/COPYING.txt", z.read("lame/COPYING"))
            records["lame"] = dict(repo="https://svn.code.sf.net/p/lame/svn/trunk/lame",
                                   revision="7175", files=len(z.namelist()), sha256=digest(lame),
                                   notice_inputs=["COPYING"])
    data["supplemental_candidate_inputs"] = records


def sources(data, kit):
    records = {}
    missing = set(data["checkouts"])
    pins = data["archive_pins"].copy()
    for path in sorted((BACKUP / "sources").iterdir()):
        if path.name in pins:
            checked(path, pins.pop(path.name))
        if path.name == "mujs_1.3.8-1_patch.zip":
            records[path.name] = dict(sha256=digest(path))
        elif tarfile.is_tarfile(path):
            with tarfile.open(path) as t:
                commit = t.pax_headers.get("comment")
                matched = commit in data["checkouts"]
                if not matched and path.name not in ("libass-0.17.5.tar.gz", "nsis-65c6313.tar.gz",
                                                      "cppwinrt-2.0.250303.1.tar.gz", "mujs-1.3.8.tar.gz"):
                    continue
                missing.discard(commit)
                records[path.name] = dict(sha256=digest(path), pax_comment=commit, checkout_match=matched)
                project = path.name.split("-")[0]
                for m in t:
                    if not m.isfile() or m.name.count("/") != 1:
                        continue
                    base = Path(m.name).name
                    if re.match("(copyright|license|copying|notice)", base, re.I):
                        notice(project + "/" + base + ".txt", t.extractfile(m).read())
                    if project == "subrandr" and base == "Cargo.lock":
                        data["subrandr_lock_inputs"] = subrandr(t.extractfile(m).read(), kit)
        else:
            continue
        kit.write(path, "upstream/" + path.name, compress_type=zipfile.ZIP_STORED)
    if missing or pins:
        raise ValueError(f"Missing {missing} or {pins}")
    data["source_snapshots"] = records


def jar_evidence(archive):
    classes, headers, missing = set(), {}, []
    with tarfile.open(archive) as source:
        for m in source:
            if not m.isfile() or not m.name.endswith(".java"):
                continue
            raw = source.extractfile(m).read()
            package = re.search(rb"(?m)^\s*package\s+([\w.]+)\s*;", raw)
            if not package:
                continue
            name = package[1].decode().replace(".", "/") + "/" + Path(m.name).stem
            classes.add(name)
            block = raw[:package.start()].strip()
            if block:
                headers.setdefault(block, []).append(name)
            else:
                missing.append(name)
    notice("candidate/libbluray/java-headers.txt", b"\n\n".join(
        "\n".join(names).encode() + b"\n" + h for h, names in headers.items()))
    report = {"candidate_files_without_header": missing}
    with zipfile.ZipFile(checked(BACKUP / "libmpv.zip", REFERENCE_ARCHIVE)) as sdk_zip:
        for path in sdk_zip.namelist():
            if not path.endswith(".jar"):
                continue
            with zipfile.ZipFile(io.BytesIO(sdk_zip.read(path))) as jar:
                names = {x[:-6].split("$")[0] for x in jar.namelist() if x.endswith(".class")}
                report[path] = dict(top_level_names=len(names), absent_from_candidate=sorted(names - classes),
                                    manifest=jar.read("META-INF/MANIFEST.MF").decode())
    return report


def candidates(data):
    # Never merge hypothesis-driven downloads into the matching source set.
    directory = BACKUP / "candidates"
    candidates = json.loads((directory / "inputs.json").read_bytes())
    for name, entry in candidates.items():
        archive = directory / (name + ".tar.gz")
        if name in {"libass", "libplacebo"}:
            archive = BACKUP / "sources" / f"candidate-{name}.tar.gz"
        if not archive.exists():
            continue
        with tarfile.open(archive) as t:
            if t.pax_headers.get("comment") != entry["commit"]:
                raise ValueError(f"Unexpected candidate {name}")
            entry["snapshot_sha256"] = digest(archive)
            texts = []
            for m in t:
                if not m.isfile():
                    continue
                rel = m.name.split("/", 1)[-1]
                base = Path(m.name).name
                if name == "ffnvcodec" and rel.startswith("include/") and rel.endswith(".h"):
                    header = t.extractfile(m).read().split(b"*/", 1)[0]
                    if b"copyright" in header.lower() and len(header) < 4000:
                        notice("candidate/" + name + "/" + base + ".txt", header + b"*/\n")
                        texts.append(rel)
                if (rel in {"docs/FTL.TXT", "docs/GPLv2.TXT"} or
                        (rel == base and re.match("(copyright|licen[sc]e|copying|notice|patents)", base, re.I))):
                    content = t.extractfile(m).read()
                    if b"\x00" in content or len(content) > 300000:
                        continue
                    notice("candidate/" + name + "/" + base + ".txt", content)
                    texts.append(rel)
            entry["notice_inputs"] = texts
    data["candidate_only_32b91ae_not_attested"] = candidates
    data["jar_name_comparison_only"] = jar_evidence(directory / "libbluray.tar.gz")


def subrandr(lock, kit):
    items = []
    for p in tomllib.loads(lock.decode())["package"]:
        if "source" not in p:
            continue
        name = p["name"] + "-" + p["version"]
        archive = checked(BACKUP / "subrandr" / (name + ".crate"), p["checksum"])
        package, texts = crates(archive)
        kit.write(archive, "subrandr-crates/" + archive.name, compress_type=zipfile.ZIP_STORED)
        files = {}
        for filename, text in texts.items():
            rel = "subrandr-crates/" + sha(text) + ".txt"
            notice(rel, text)
            files[filename] = rel
        items.append(dict(crate=name, sha256=p["checksum"], declared=package.get("license"), texts=files))
    return items


if __name__ == "__main__":
    data, dll, details = sdk()
    with zipfile.ZipFile(BACKUP / "PARTIAL-sources.zip", "w", zipfile.ZIP_DEFLATED) as kit:
        kit.writestr("INCOMPLETE.txt", "Local investigation only. See docs/NATIVE-AUDIT.md. Missing linked sources.")
        kit.writestr("build-details.md", details)
        image(data, dll, details, kit)
        sources(data, kit)
        candidates(data)
        producer_logs(data, kit)
        supplemental_inputs(data)
        REPORT.write_bytes((json.dumps(data, indent=2) + "\n").encode())
        kit.write(REPORT, REPORT.name)
        for p in sorted(NOTICES.rglob("*")):
            if p.is_file() and "candidate" not in p.relative_to(NOTICES).parts:
                kit.write(p, p.relative_to(LICENSES).as_posix())
    print("Wrote local partial source kit. SDK redistribution remains blocked.")
