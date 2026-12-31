"""Run version, publishing and maintenance commands in a disposable checkout."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import textwrap


workflow = Path(".github/workflows/container.yml").read_text()


def step(name):
    block = workflow.split("      - name: " + name, 1)[1].split("\n      - name:", 1)[0]
    return textwrap.dedent(block.split("        run: |\n", 1)[1])


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    (root / "container").mkdir()
    (root / "bin").mkdir()
    for name in ("bin/workspace-version", "bin/update-container-pins", "container/pins.env",
                 "rust-toolchain.toml", "Containerfile", "Makefile"):
        shutil.copy(name, root / name)

    def run(*args, status=0, **variables):
        env = dict(os.environ, PATH=f"{root}/bin:{os.environ['PATH']}", TMPDIR=directory,
                   GITHUB_STEP_SUMMARY=str(root / "summary"), **variables)
        result = subprocess.run(args, cwd=root, env=env, text=True, capture_output=True)
        assert result.returncode == status, result
        return result.stdout.strip()

    def stub(name, body):
        path = root / "bin" / name
        path.write_text("#!/bin/sh\nset -eu\n" + body)
        path.chmod(0o755)

    manifest = root / "Cargo.toml"
    for field in ("", 'version = "wrong"', 'version = "0.1"', 'version = "1.2.3"\nversion = "0.4.4"'):
        manifest.write_text('[package]\nversion = "1.1.1"\n[workspace.package]\n' + field)
        run("bin/workspace-version", status=1)
    manifest.write_text('[workspace.package]\n\nversion = "1.2.3"\n[other]\nversion = "4.5.6"')
    assert run("bin/workspace-version") == "1.2.3"
    stub("publish-container", 'test "$#" = 2 && test "$1" = --registry && test "$2" = example.org/test')
    run("make", "publish-container", "CONTAINER_REGISTRY=example.org/test")

    stub("curl", r'''
. container/pins.env
for url do :; done
sum=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
case "$url" in
    *token*) echo '{"token":"fixture"}' ;;
    *manifests*) echo "Docker-Content-Digest: sha256:$sum"
        if [ "$MODE" = fail ]; then exit 22; fi ;;
    *.sha256) echo "$sum  $(basename "$url" .sha256)" ;;
    *checksums.txt)
        echo "$sum  trivy_${TRIVY_VERSION}_Linux-64bit.tar.gz"
        if [ "$MODE" = malformed ]; then sum=bogus; fi
        echo "$sum  trivy_${TRIVY_VERSION}_Linux-ARM64.tar.gz" ;;
    *) exit 1 ;;
esac
''')
    paths = [root / "container/pins.env", root / "Containerfile"]
    original = [path.read_bytes() for path in paths]
    for mode in ("fail", "malformed"):
        run("bin/update-container-pins", "--apply", MODE=mode, status=1)
        assert original == [path.read_bytes() for path in paths]
    pins = ["bash", "-eo", "pipefail", "-c", step("Check upstream container digest pins")]
    run(*pins, MODE="fail", status=1)
    assert not (root / "summary").exists()
    # Drift must be visible on a green run, not only inside its summary.
    output = run(*pins, MODE="valid")
    assert "::warning " in output, output
    assert "updates available" in (root / "summary").read_text()
    run("bin/update-container-pins", "--apply", MODE="valid")
    run("bin/update-container-pins", "--check", MODE="valid")

    stub("scan-container", 'echo "$@" > scanned')
    stub("gh", r'''
case "$2" in
    view)
        case "$MODE" in
            missing) echo '{"tagName":"v1","assets":[]}' ;;
            api-error) exit 11 ;;
            *) echo '{"tagName":"v1","assets":[{"name":"test.oci.tar"}]}' ;;
        esac ;;
    download)
        test "$3" = v1
        if [ "$MODE" = download-error ]; then exit 12; fi
        for dir do :; done
        touch "$dir/test.oci.tar" ;;
esac
''')
    rescan = ["bash", "-eo", "pipefail", "-c", step("Rescan latest published release")]
    for mode, code in (("api-error", 11), ("download-error", 12)):
        run(*rescan, MODE=mode, status=code)
        assert not (root / "scanned").exists()
    run(*rescan, MODE="missing")
    assert (root / "scanned").read_text().strip() == "--lock-only"
    run(*rescan, MODE="present")
    assert (root / "scanned").read_text().strip().endswith("/test.oci.tar")
    print("ok: workspace versions, registry destination, pin validation and scheduled rescans")
