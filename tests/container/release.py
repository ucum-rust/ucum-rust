"""Exercise the release workflow's Bash steps offline, without publishing anything."""

from pathlib import Path
import hashlib
import os
import shutil
import subprocess
import tempfile
import textwrap

workflow = Path(".github/workflows/release.yml").read_text()
build, release = workflow.split("\n  release:\n", 1)
assert "    needs: [build, containers]\n" in release
# Each architecture's image runs on its own kind of machine before publishing.
containers = build.split("\n  containers:\n", 1)[-1]
assert containers != build
for arch, runner in (("amd64", "ubuntu-latest"), ("arm64", "ubuntu-26.04-arm")):
    assert f"- arch: {arch}\n            os: {runner}\n" in containers
assert "continue-on-error" not in containers
before_upload, _ = build.split("uses: actions/upload-artifact@", 1)
before_publish, _ = release.split("uses: actions/attest-build-provenance@", 1)
assert "gh release create" not in before_publish
assert "bin/make-container --out-dir target/dist amd64 arm64" in before_upload


def step(section, name):
    body = section.split(f"      - name: {name}\n", 1)[1].split("\n      - ", 1)[0]
    assert "continue-on-error" not in body
    if section == before_upload:
        assert "if: runner.os == 'Linux'" in body
    return textwrap.dedent(body.split("        run: |\n", 1)[1])


gate = step(before_upload, "Verify and scan release containers")
sign = step(before_upload, "Sign the scanned release bundles when a key is configured")
assert before_upload.index("bin/scan-container") < before_upload.index("CONTAINER_SIGNING_KEY_PEM")
check = step(before_publish, "Check scanned container files")
smoke = step(containers, "Run the image this release publishes")
assert "verify-container --load-and-test" in smoke
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    dist = root / "target/dist"
    dist.mkdir(parents=True)
    (root / "bin").mkdir()
    # Stand in only for external operations. Exercise the actual archive selection,
    # shell exit handling and checksum verification from release.yml.
    for name in ("verify-container", "scan-container"):
        command = root / "bin" / name
        command.write_text("""#!/bin/sh
for file in "$@"; do
    [ "$file" != --offline ] || continue
    [ -f "$file" ] || exit 2
    echo "$0 $file" >> calls
    [ "$0:$file" != "$FAIL" ] || exit 42
done
""")
        command.chmod(0o755)

    def run(script, fail="", key="", arch="amd64"):
        result = subprocess.run(
            ["bash", "-eo", "pipefail", "-c", script], cwd=root,
            env=dict(os.environ, GITHUB_REF_NAME="v1.2.3", FAIL=fail,
                     CONTAINER_SIGNING_KEY_PEM=key, TMPDIR=tmp, ARCH=arch),
            capture_output=True, text=True,
        )
        return result.returncode

    archives = []
    for arch in ("amd64", "arm64"):
        base = f"ucum-1.2.3-linux-{arch}"
        archive = dist / f"{base}.oci.tar"
        archive.write_text(arch)
        archives.append(archive.relative_to(root))
        for suffix in ("sbom.cdx.json", "provenance.intoto.json"):
            (dist / f"{base}.{suffix}").write_text("{}")
        files = sorted(dist.glob(f"{base}.*"))
        (dist / f"{base}.sha256").write_text("".join(
            f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n" for f in files
        ))
    assert run(gate) == 0
    calls = (root / "calls").read_text().splitlines()
    for command in ("verify-container", "scan-container"):
        for archive in archives:
            assert f"bin/{command} {archive}" in calls
            assert run(gate, f"bin/{command}:{archive}") != 0
    for archive, arch in zip(archives, ("amd64", "arm64")):
        # The fake verifier fails on anything that is not a file, so this also
        # checks the options come first and the archive name is right.
        (root / "bin/verify-container").write_text(f"""#!/bin/sh
[ "$1 $2" = "--load-and-test {archive}" ] || exit 2
""")
        assert run(smoke, arch=arch) == 0
    assert run(sign) == 0
    assert not list(dist.glob("*.sig"))
    if shutil.which("ssh-keygen"):
        (root / "container").mkdir()
        shutil.copy("container/pins.env", root / "container")
        assert run(sign, key="invalid key") != 0
        key = root / "test-key"
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", key], check=True)
        assert run(sign, key=key.read_text()) == 0
        for manifest in [*dist.glob("*.sha256"), *dist.glob("*.provenance.intoto.json")]:
            assert Path(f"{manifest}.sig").is_file()
    assert run(check) == 0
    (root / archives[1]).write_text("changed after scanning")
    assert run(check) != 0
    (root / archives[0]).unlink()
    assert run(gate) != 0
