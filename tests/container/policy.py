"""Exercise production checks with offline Trivy, Podman and zot fixtures."""

from hashlib import sha256
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    (root / "bin").mkdir()
    (root / "container").mkdir()
    shutil.copy("bin/scan-container", root / "bin")
    shutil.copy("container/pins.env", root / "container")
    env = dict(os.environ, PATH=f"{root}/bin:{os.environ['PATH']}", FIXTURE=directory)

    def shim(name, script):
        path = root / "bin" / name
        path.write_text("#!/bin/sh\nset -eu\n" + script)
        path.chmod(0o755)

    def run(*args, error="", **variables):
        result = subprocess.run(args, env={**env, **variables}, capture_output=True, text=True)
        assert (result.returncode != 0) == bool(error) and error in result.stderr, result

    shim("trivy", 'while [ "$1" != --output ]; do shift; done\ncp "$FIXTURE/report" "$2"\n')
    exception = dict(id="CVE-1", package="foo", owner="sec", reason="pending",
                     mitigation="isolated", expires="2099-01-01")
    packages = [{"Name": name} for name in ["clap", *map(str, range(10))]]

    def scan(error="", exceptions=(exception,), **fields):
        vulnerability = dict(VulnerabilityID="CVE-1", PkgName="foo", Severity="HIGH")
        vulnerability.update(fields)
        report = {"Type": "cargo", "Packages": packages, "Vulnerabilities": [vulnerability]}
        (root / "report").write_text(json.dumps({"Results": [report]}))
        (root / "container/vulnerability-exceptions.json").write_text(
            json.dumps({"schemaVersion": 1, "exceptions": exceptions}))
        run(root / "bin/scan-container", "--offline", "--lock-only", error=error)

    scan()
    scan("missing required field", [dict(id="CVE-1")])
    scan("expired", [dict(exception, expires="2020-01-01")])
    scan("policy=unfixed", [])
    for severity in ("HIGH", "CRITICAL"):
        scan("policy=fixable", Severity=severity, FixedVersion="1.0")
    url = "https://www.cisa.gov/known-exploited-vulnerabilities-catalog"
    for source in ({"CisaKnownExploited": True}, {"KnownExploited": True},
                   {"References": [url]}, {"DataSource": {"URL": url}}):
        scan("policy=KEV", Severity="MEDIUM", **source)

    shim("podman", '''
host=$(echo "$2" | cut -d/ -f1)
if [ "$host" = gcr.io ] && [ -n "$FAIL" ]; then echo "$FAIL" >&2; exit 125; fi
echo "registry $host is blocked in $CONTAINERS_REGISTRIES_CONF" >&2
exit 125
''')
    run("bin/check-registry-block", "empty-auth", FAIL="")
    for failure in ("DNS error", "manifest unknown", "registry docker.io is blocked in config"):
        run("bin/check-registry-block", "empty-auth", FAIL=failure, error="no explicit policy denial")

    shim("curl", 'for url do :; done\ncat "$FIXTURE/$(basename "$url")"\n')
    archives, members = [], []
    for arch in ("amd64", "arm64"):
        content = json.dumps({"test": arch}).encode()
        digest = "sha256:" + sha256(content).hexdigest()
        (root / digest).write_bytes(content)
        members.append({"digest": digest})
        archive = root / f"{arch}.tar"
        archives.append(archive)
        with tarfile.open(archive, "w") as out:
            index = json.dumps({"manifests": [members[-1]]}).encode()
            info = tarfile.TarInfo("index.json")
            info.size = len(index)
            out.addfile(info, io.BytesIO(index))
    command = ["python3", "bin/check-zot-manifests.py", "local", "tag"]
    (root / "tag").write_bytes(content)
    run(*command, archives[-1])
    run(*command, archives[0], error="digest mismatch")
    (root / "tag").write_text(json.dumps({"manifests": members[:1]}))
    run(*command, *archives, error="digest mismatch")
    (root / "tag").write_text(json.dumps({"manifests": members[::-1]}))
    run(*command, *archives)
    (root / digest).write_bytes(b"changed")
    run(*command, *archives, error="incorrect manifest")
    print("ok: scanner policy, registry denials and single/multi-architecture zot digests")
