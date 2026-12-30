"""Generate three schema-validated files. Never submit or publish."""
import argparse
import json
import re
import subprocess
from package_windows import ASSETS, TARGET, VERSION, NAME, digest

ID = "DDRMin.MinFrame"
REPO = "https://github.com/DDRMin/MinFrame"
SCHEMA = "1.10.0"


def generate(version, installer, out, license_name):
    if not re.fullmatch(r"\d+\.\d+\.\d+(-[a-z]+(\.\d+)?)?", version):
        raise ValueError("Invalid version")
    if installer.name != f"MinFrame-{version}-windows-x64-setup.exe":
        raise ValueError("Installer name mismatch")
    folder = out / "manifests/d/DDRMin/MinFrame" / version
    folder.mkdir(parents=True, exist_ok=True)

    def write(kind, suffix, fields):
        (folder / f"{ID}{suffix}.yaml").write_text(
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{SCHEMA}.schema.json\n\n"
            f"PackageIdentifier: {ID}\nPackageVersion: '{version}'\n{fields}\n"
            f"ManifestType: {kind}\nManifestVersion: {SCHEMA}\n", encoding="utf8")

    write("version", "", "DefaultLocale: en-US")
    write("defaultLocale", ".locale.en-US", f"""PackageLocale: en-US
Publisher: DDRMin
PublisherUrl: https://github.com/DDRMin
PublisherSupportUrl: {REPO}/issues
PackageName: MinFrame
PackageUrl: {REPO}
License: {json.dumps(license_name)}
ShortDescription: Native video and audio player for Windows 11 x64.""")
    write("installer", ".installer", f"""InstallerType: exe
Scope: user
MinimumOSVersion: 10.0.22000.0
UpgradeBehavior: install
InstallerSwitches:
  Silent: /S
  SilentWithProgress: /S /PROGRESS
  InstallLocation: /D=<INSTALLPATH>
AppsAndFeaturesEntries:
- DisplayName: MinFrame
  Publisher: DDRMin
  DisplayVersion: '{version}'
  ProductCode: {ID}
Installers:
- Architecture: x64
  InstallerUrl: {REPO}/releases/download/v{version}/{installer.name}
  InstallerSha256: {digest(installer).upper()}""")
    subprocess.run(["winget", "validate", "--manifest", folder, "--disable-interactivity"], check=True)
    return folder


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()
    if not args.preview and "-" in VERSION:
        raise SystemExit("Stable versions only")
    license_name = "Local evaluation only - redistribution pending"
    if not args.preview:
        license_name = (ASSETS / "approved-license.txt").read_text(encoding="utf8").strip()
        if not license_name:
            raise ValueError("Missing reviewed license")
    print(generate(VERSION, TARGET / "dist" / f"{NAME}-setup.exe",
                   TARGET / ("winget-preview" if args.preview else "winget"), license_name))
