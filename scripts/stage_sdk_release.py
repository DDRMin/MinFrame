"""Stage the reviewed SDK privately. No network, uploads or tag creation."""
import shutil
import tempfile
import zipfile
from pathlib import Path

from package_windows import SDK_DIR as BACKUP
from package_windows import ASSETS, digest
from release_guard import SOURCE_DOCS, check_sdk


def stage():
    sdk = BACKUP / "libmpv.zip"
    check_sdk(sdk)
    destination = BACKUP / "release"
    if destination.exists():
        raise SystemExit("Preserve the previous release directory separately before staging again")
    with tempfile.TemporaryDirectory(dir=BACKUP) as temp:
        files = Path(temp) / "release"
        files.mkdir()
        for path in (sdk, BACKUP / "libmpv-source.zip", ASSETS / "sdk-audit.json"):
            shutil.copyfile(path, files / path.name)
        check_sdk(files / sdk.name)
        with zipfile.ZipFile(files / "libmpv-source.zip") as source:
            for name in SOURCE_DOCS:
                (files / name).write_bytes(source.read(name))
        sums = "".join(f"{digest(p)}  {p.name}\n" for p in sorted(files.iterdir()))
        (files / "SHA256SUMS.txt").write_bytes(sums.encode("ascii"))
        files.rename(destination)
    print(f"Private staging complete at {destination}. Upload requires separate approval.")


if __name__ == "__main__":
    stage()
