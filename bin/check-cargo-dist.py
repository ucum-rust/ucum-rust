"""Check the cargo-dist release before publishing, or list its expected files."""

import hashlib
import json
import sys
import tarfile
import zipfile
from pathlib import Path

# Never take download URLs or filesystem paths from the manifest being checked.
ARCHIVES = {
    f"ucum-cli-{arch}-{platform}.{extension}": f"{arch}-{platform}"
    for arch in ("aarch64", "x86_64")
    for platform, extension in (
        ("apple-darwin", "tar.gz"),
        ("unknown-linux-gnu", "tar.gz"),
        ("unknown-linux-musl", "tar.gz"),
        ("pc-windows-msvc", "zip"),
    )
}
ARTIFACTS = {
    "ucum-cli-installer.sh",
    "ucum-cli-installer.ps1",
    "sha256.sum",
    *ARCHIVES,
    *(name + ".sha256" for name in ARCHIVES),
}
FILES = {"dist-manifest.json", *ARTIFACTS}
ROOT = Path(__file__).resolve().parent.parent
LICENSES = [
    ROOT / "LICENSE.md",
    ROOT / "LICENSE-APACHE",
    ROOT / "LICENSE-MIT",
    ROOT / "ucum-core/data/UCUM-LICENSE.md",
]
LICENSE_DIRS = ("apache-2.0", "bsd-3-clause", "gpl-2.0-only", "gpl-3.0-only", "mit")


def check_installers(directory, version, manifest, release):
    # The pinned cargo-dist templates embed the default URL separately from
    # the version shown to users. Staged installs override that URL.
    url = f"https://github.com/ucum-rust/ucum-rust/releases/download/v{version}"
    hosting = release["hosting"]["github"]
    if hosting["artifact_base_url"] + hosting["artifact_download_path"] != url:
        raise ValueError(f"expected release URL {url}")
    settings = {
        "ucum-cli-installer.sh": {
            'APP_NAME="ucum-cli"',
            f'APP_VERSION="{version}"',
            f'ARTIFACT_DOWNLOAD_URLS="{url}"',
        },
        "ucum-cli-installer.ps1": {
            "$app_name = 'ucum-cli'",
            f"$app_version = '{version}'",
            f'$ArtifactDownloadUrls = @("{url}")',
        },
    }
    for name, expected in settings.items():
        artifact = manifest["artifacts"][name]
        if (
            artifact["kind"] != "installer"
            or f"{url}/{name}" not in artifact["install_hint"]
        ):
            raise ValueError(f"incorrect installer metadata for {name}")
        text = (directory / name).read_text(encoding="utf-8")
        if expected.difference(line.strip() for line in text.splitlines()):
            raise ValueError(f"{name} does not target ucum-cli v{version} at {url}")


def check_installer_digests(directory):
    # A changed archive must make the installer that downloads it refuse.
    for name, suffix in (
        ("ucum-cli-installer.sh", ".tar.gz"),
        ("ucum-cli-installer.ps1", ".zip"),
    ):
        text = (directory / name).read_text(encoding="utf-8")
        for archive in sorted(a for a in ARCHIVES if a.endswith(suffix)):
            digest = hashlib.sha256((directory / archive).read_bytes()).hexdigest()
            if digest not in text:
                raise ValueError(f"{name} does not verify the checksum of {archive}")


def archive_files(path, triple):
    # PowerShell expects a flat ZIP. The shell installer strips one directory.
    if path.suffix == ".zip":
        with zipfile.ZipFile(path) as archive:
            for member in archive.infolist():
                if not member.is_dir():
                    yield member.filename, archive.read(member)
    else:
        prefix = f"ucum-cli-{triple}/"
        with tarfile.open(path, "r:gz") as archive:
            for member in archive:
                if member.isdir():
                    continue
                if not member.isfile() or not member.name.startswith(prefix):
                    raise ValueError(f"unexpected entry in {path.name}: {member.name}")
                name = member.name[len(prefix) :]
                if name == "ucum" and not member.mode & 0o111:
                    raise ValueError(f"{path.name} contains a non-executable {name}")
                with archive.extractfile(member) as source:
                    yield name, source.read()


def check_archive(path, artifact, triple, licenses):
    if (
        artifact["kind"] != "executable-zip"
        or artifact["target_triples"] != [triple]
        or artifact["checksum"] != path.name + ".sha256"
    ):
        raise ValueError(f"incorrect manifest entry for {path.name}")

    files = set()
    for name, contents in archive_files(path, triple):
        if name in files or not contents:
            raise ValueError(f"{path.name} contains a duplicate or empty {name}")
        files.add(name)
        if name in licenses and contents != licenses[name]:
            raise ValueError(f"{path.name} contains an incorrect {name}")

    exe = "ucum.exe" if path.suffix == ".zip" else "ucum"
    required = {exe, "THIRD-PARTY-NOTICES.md", "README.md", *licenses}
    # cargo-dist lists LICENSES as a single asset, even in a flat ZIP.
    declared = [asset["path"] for asset in artifact["assets"]]
    expected = {name.partition("/")[0] for name in required}
    if sorted(declared) != sorted(expected):
        raise ValueError(f"incorrect manifest asset list for {path.name}")
    missing = required - files
    if missing:
        raise ValueError(f"{path.name} missing: {', '.join(sorted(missing))}")
    extra = files - required
    if extra:
        raise ValueError(f"{path.name} unexpected files: {', '.join(sorted(extra))}")


def check_bundle(directory, version, installer_digests=True):
    for name in FILES:
        path = directory / name
        if not path.is_file() or not path.stat().st_size:
            raise ValueError(f"missing or empty {path}")

    manifest = json.loads((directory / "dist-manifest.json").read_bytes())
    if manifest.get("announcement_tag") != f"v{version}":
        raise ValueError(f"expected release tag v{version}")
    (release,) = manifest["releases"]
    if release["app_version"] != version or release["app_name"] != "ucum-cli":
        raise ValueError(f"expected a ucum-cli v{version} manifest")
    if (
        set(manifest["artifacts"]) != ARTIFACTS
        or set(release["artifacts"]) != ARTIFACTS
    ):
        raise ValueError("manifest does not list the expected cargo-dist artifacts")

    check_installers(directory, version, manifest, release)
    # spec/07 rule 2. Compare the actual license bytes with this checkout.
    licenses = {path.name: path.read_bytes() for path in LICENSES}
    for directory_name in LICENSE_DIRS:
        name = f"LICENSES/{directory_name}/index.md"
        licenses[name] = (ROOT / name).read_bytes()
    checksums = []
    for name in sorted(ARCHIVES):
        path = directory / name
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        line = f"{digest} *{name}\n".encode()
        if (directory / (name + ".sha256")).read_bytes() != line:
            raise ValueError(f"checksum mismatch for {path}")
        checksums.append(line)
        check_archive(path, manifest["artifacts"][name], ARCHIVES[name], licenses)
    if (directory / "sha256.sum").read_bytes() != b"".join(checksums):
        raise ValueError(f"inconsistent sha256.sum in {directory}")
    if installer_digests:
        check_installer_digests(directory)


if __name__ == "__main__":
    if sys.argv[1:] == ["--list"]:
        print(*sorted(FILES), sep="\n")
    elif len(sys.argv) == 3 or sys.argv[3:] == ["--installers-predate-digests"]:
        try:
            check_bundle(Path(sys.argv[1]), sys.argv[2], len(sys.argv) == 3)
        except (
            OSError,
            ValueError,
            KeyError,
            TypeError,
            tarfile.TarError,
            zipfile.BadZipFile,
        ) as error:
            raise SystemExit(f"error: {error}") from error
    else:
        raise SystemExit(
            "usage: check-cargo-dist.py --list | DIRECTORY VERSION "
            "[--installers-predate-digests]"
        )
