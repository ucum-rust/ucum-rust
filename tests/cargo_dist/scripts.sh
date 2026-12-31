#!/bin/sh
# Offline round trip through the release scripts with disposable assets.
set -eu
work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-dist-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir -p "$work/bin" "$work/target/cargo-dist"
cp bin/install-cargo-dist bin/make-cargo-dist bin/publish-cargo-dist bin/workspace-version bin/release-checksums.sh "$work/bin/"
cp bin/check-cargo-dist.py "$work/bin/"
cp -R LICENSES LICENSE.md LICENSE-MIT LICENSE-APACHE "$work/"
mkdir -p "$work/ucum-core/data"
cp ucum-core/data/UCUM-LICENSE.md "$work/ucum-core/data/"
cp Cargo.toml "$work"
cd "$work"
export PATH="$work/bin:$PATH"
version=$(bin/workspace-version)
DIST_VERSION=$(sed -n 's/^CARGO_DIST_VERSION=//p' bin/install-cargo-dist)
test -n "$DIST_VERSION"
export version DIST_VERSION

cat >bin/dist <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    --version) echo "cargo-dist $DIST_VERSION" ;;
    build)
        mkdir -p target/distrib
        # As cargo-dist does, take archive digests from a local dist manifest.
        checksums=$(python3 -c '
import glob, json
for path in glob.glob("target/distrib/*-dist-manifest.json"):
    for name, artifact in json.load(open(path))["artifacts"].items():
        print(name, artifact["checksums"]["sha256"])
')
        url="https://github.com/ucum-rust/ucum-rust/releases/download/v$version"
        cat >target/distrib/ucum-cli-installer.sh <<SCRIPT
APP_NAME="ucum-cli"
APP_VERSION="$version"
ARTIFACT_DOWNLOAD_URLS="$url"
SCRIPT
        printf '%s\n' "$checksums" | while read -r name digest; do
            case "$name" in *.tar.gz)
                echo "_checksum_value=\"$digest\"" >>target/distrib/ucum-cli-installer.sh ;;
            esac
        done
        cat >target/distrib/ucum-cli-installer.ps1 <<SCRIPT
\$app_name = 'ucum-cli'
\$app_version = '$version'
\$ArtifactDownloadUrls = @("$url")
  Invoke-DownloadFile -client \$wc -url \$url -path \$dir_path
SCRIPT
        ;;
    manifest) cat fixture.json ;;
    *) exit 2 ;;
esac
EOF
cat >bin/gh <<'EOF'
#!/bin/sh
set -eu
case "$1 $2" in
    "release view") (cd remote && ls -1) ;;
    "release upload")
        shift 4
        while [ "$1" != -R ]; do
            echo "$1" >>uploads
            cp "$1" remote/
            shift
        done ;;
    *) exit 2 ;;
esac
EOF
cat >bin/curl <<'EOF'
#!/bin/sh
set -eu
name=${4##*/}
cp "remote/$name" "$3"
# A transfer can fail even after returning bytes.
if [ "$name" = "${FAIL_DOWNLOAD:-}" ]; then
    echo partial >"$3"
    exit 18
fi
EOF
chmod +x bin/dist bin/gh bin/curl
bin/install-cargo-dist bin
test "$(bin/cargo-dist --version)" = "cargo-dist $DIST_VERSION"
# A cached dist does not establish which executable Cargo will run.
mv bin/cargo-dist saved-link
cat >bin/cargo-dist <<'EOF'
#!/bin/sh
echo "cargo-dist ${PLUGIN_VERSION:-0.0.0}"
exit "${PLUGIN_STATUS:-0}"
EOF
chmod +x bin/cargo-dist
if bin/install-cargo-dist bin 2>error; then exit 1; fi
grep -Fq 'bin/cargo-dist' error
test "$(bin/cargo-dist --version)" = "cargo-dist 0.0.0"
if PLUGIN_VERSION="$DIST_VERSION" PLUGIN_STATUS=1 bin/install-cargo-dist bin 2>error; then exit 1; fi
grep -Fq 'bin/cargo-dist' error
mv saved-link bin/cargo-dist

python3 - "$version" <<'PY'
import hashlib
import json
import shutil
import sys
import tarfile
import zipfile
from pathlib import Path

version = sys.argv[1]
host = "https://github.com"
download = f"/ucum-rust/ucum-rust/releases/download/v{version}"
artifacts = {"sha256.sum": {}}
for name in ("ucum-cli-installer.sh", "ucum-cli-installer.ps1"):
    artifacts[name] = {"kind": "installer", "install_hint": f"{host}{download}/{name}"}
licenses = ["LICENSE.md", "LICENSE-APACHE", "LICENSE-MIT", "UCUM-LICENSE.md"]
for arch in ("x86_64", "aarch64"):
    for os in ("apple-darwin", "unknown-linux-musl", "unknown-linux-gnu", "pc-windows-msvc"):
        triple = f"{arch}-{os}"
        windows = os == "pc-windows-msvc"
        ext = ".zip" if windows else ".tar.gz"
        name = f"ucum-cli-{triple}{ext}"
        exe = "ucum.exe" if windows else "ucum"
        assets = [exe, "LICENSES", "README.md", "THIRD-PARTY-NOTICES.md", *licenses]
        artifacts[name] = {
            "kind": "executable-zip", "target_triples": [triple],
            "checksum": name + ".sha256", "assets": [{"path": p} for p in assets],
        }
        artifacts[name + ".sha256"] = {}
        if os == "unknown-linux-gnu":
            continue  # use the matching musl input
        base = Path(f"ucum-{version}-{triple}")
        base.mkdir()
        shutil.copytree("LICENSES", base / "LICENSES")
        for file in licenses:
            shutil.copyfile("ucum-core/data/" + file if file == "UCUM-LICENSE.md" else file, base / file)
        for file in (exe, "README.md", "THIRD-PARTY-NOTICES.md"):
            (base / file).write_text(file)
        (base / exe).chmod(0o755)
        src = Path(f"{base}{ext}")
        if windows:
            with zipfile.ZipFile(src, "w") as archive:
                for file in base.rglob("*"):
                    if file.is_file():
                        archive.write(file)
        else:
            with tarfile.open(src, "w:gz") as archive:
                archive.add(base)
        Path(f"{src}.sha256").write_text(hashlib.sha256(src.read_bytes()).hexdigest() + "\n")

release = {"app_name": "ucum-cli", "app_version": version, "artifacts": list(artifacts)}
release["hosting"] = {"github": {"artifact_base_url": host, "artifact_download_path": download}}
manifest = {"announcement_tag": f"v{version}", "releases": [release], "artifacts": artifacts}
Path("fixture.json").write_text(json.dumps(manifest))
PY

dir=target/cargo-dist
echo keep >"$dir/unrelated"
# Missing and incorrect source checksums must stop the build before dist runs.
sum="ucum-$version-x86_64-apple-darwin.tar.gz.sha256"
mv "$sum" original
if bin/make-cargo-dist . "$dir"; then exit 1; fi
mv original "$sum"
zip="ucum-$version-aarch64-pc-windows-msvc.zip"
cp "$zip" original
echo stale >>"$zip"
if bin/make-cargo-dist . "$dir"; then exit 1; fi
mv original "$zip"
test ! -e target/distrib
bin/make-cargo-dist . "$dir"
test "$(cat "$dir/unrelated")" = keep
# Each installer checks the digest of every archive it can download.
for archive in "$dir"/ucum-cli-*.tar.gz; do
    digest=$(cut -d' ' -f1 "$archive.sha256")
    grep -Fq "_checksum_value=\"$digest\"" "$dir/ucum-cli-installer.sh"
done
for archive in "$dir"/ucum-cli-*.zip; do
    digest=$(cut -d' ' -f1 "$archive.sha256")
    grep -Fq "\"${archive##*/}\" = \"$digest\"" "$dir/ucum-cli-installer.ps1"
done
grep -Fq '[System.Security.Cryptography.SHA256]::Create()' "$dir/ucum-cli-installer.ps1"
mkdir remote
bin/publish-cargo-dist
test "$(wc -l < uploads)" -eq 20
bin/publish-cargo-dist
test "$(wc -l < uploads)" -eq 20

# A release with SHA256SUMS was built by the release workflow: replacing one of
# its files would make that list wrong.
touch remote/SHA256SUMS
cp remote/ucum-cli-installer.sh saved-installer
echo stale >remote/ucum-cli-installer.sh
if bin/publish-cargo-dist 2>error; then exit 1; fi
grep -Fq SHA256SUMS error
test "$(wc -l < uploads)" -eq 20
cp saved-installer remote/ucum-cli-installer.sh
bin/publish-cargo-dist
rm remote/SHA256SUMS

sidecar=ucum-cli-x86_64-unknown-linux-musl.tar.gz.sha256
echo stale >remote/ucum-cli-installer.sh
if FAIL_DOWNLOAD="$sidecar" bin/publish-cargo-dist; then
    echo "published after a failed download" >&2
    exit 1
fi
test "$(wc -l < uploads)" -eq 20
bin/publish-cargo-dist
test "$(wc -l < uploads)" -eq 21

# Staged installation overrides the default release URL. Check the embedded
# URL even with the correct app version and a valid manifest.
for file in ucum-cli-installer.sh ucum-cli-installer.ps1; do
    sed 's|/download/v|/download/old-v|' "remote/$file" >"$dir/$file"
    if bin/publish-cargo-dist 2>error; then exit 1; fi
    grep -Fq "$file" error
    test "$(wc -l < uploads)" -eq 21
    cp "remote/$file" "$dir/"
done

for file in "$sidecar" sha256.sum dist-manifest.json; do
    echo '{"announcement_tag":"wrong"}' >"$dir/$file"
    if bin/publish-cargo-dist; then
        echo "published invalid $file" >&2
        exit 1
    fi
    test "$(wc -l < uploads)" -eq 21
    cp "remote/$file" "$dir/"
done

# The original mismatch had valid checksums but advertised an absent file.
python3 - "$dir/dist-manifest.json" <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
manifest = json.loads(path.read_bytes())
archive = manifest["artifacts"]["ucum-cli-aarch64-apple-darwin.tar.gz"]
archive["assets"].append({"path": "CHANGELOG.md"})
path.write_text(json.dumps(manifest))
PY
if bin/publish-cargo-dist; then exit 1; fi
test "$(wc -l < uploads)" -eq 21

mv "$dir" local
bin/publish-cargo-dist --check
# Releases up to 0.4.6 were published with installers that check no digests.
cp remote/ucum-cli-installer.sh saved-installer
grep -v '_checksum_value=' saved-installer >remote/ucum-cli-installer.sh
case "$version" in
    0.[0-3].* | 0.4.[0-6]) bin/publish-cargo-dist --check ;;
    *) if bin/publish-cargo-dist --check; then exit 1; fi ;;
esac
# A new build never gets that exception.
if python3 bin/check-cargo-dist.py remote "$version"; then exit 1; fi
cp saved-installer remote/ucum-cli-installer.sh
# A freshly hashed ZIP must still ship all the license texts.
python3 - <<'PY'
import hashlib
import shutil
import zipfile
from pathlib import Path


def rewrite(directory, filename, replacement):
    shutil.copytree("remote", directory)
    path = directory / "ucum-cli-x86_64-pc-windows-msvc.zip"
    with zipfile.ZipFile(path) as archive:
        entries = {p: archive.read(p) for p in archive.namelist()}
    if replacement is None:
        del entries[filename]
    else:
        entries[filename] = replacement
    with zipfile.ZipFile(path, "w") as archive:
        for name, contents in entries.items():
            archive.writestr(name, contents)
    checksum = directory / (path.name + ".sha256")
    old = checksum.read_text()
    new = f"{hashlib.sha256(path.read_bytes()).hexdigest()} *{path.name}\n"
    checksum.write_text(new)
    index = directory / "sha256.sum"
    index.write_text(index.read_text().replace(old, new))


rewrite(Path("incomplete"), "LICENSES/mit/index.md", None)
rewrite(Path("placeholder"), "UCUM-LICENSE.md", b"placeholder")
PY
if python3 bin/check-cargo-dist.py incomplete "$version" 2>error; then exit 1; fi
grep -Fq LICENSES/mit/index.md error
if python3 bin/check-cargo-dist.py placeholder "$version" 2>error; then exit 1; fi
grep -Fq 'incorrect UCUM-LICENSE.md' error

echo stale >"remote/$sidecar"
if bin/publish-cargo-dist --check; then
    echo "accepted an invalid remote checksum without a local build" >&2
    exit 1
fi
test "$(wc -l < uploads)" -eq 21
