"""Exercise production checks with offline Trivy, Podman and zot fixtures."""

from datetime import datetime, timedelta, timezone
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
    shutil.copy("bin/verify-container", root / "bin")
    shutil.copy("container/pins.env", root / "container")
    env = dict(os.environ, PATH=f"{root}/bin:{os.environ['PATH']}", FIXTURE=directory)

    def shim(name, script):
        path = root / "bin" / name
        path.write_text("#!/bin/sh\nset -eu\n" + script)
        path.chmod(0o755)

    def run(*args, error="", **variables):
        result = subprocess.run(args, env={**env, **variables}, capture_output=True, text=True)
        assert (result.returncode != 0) == bool(error) and error in result.stderr, result
        return result

    shim("trivy", '''
if [ "$1" = version ]; then cat "$FIXTURE/version"; exit 0; fi
while [ "$1" != --output ]; do shift; done
cp "$FIXTURE/report" "$2"
''')

    def database(age_days):
        updated = datetime.now(timezone.utc) - timedelta(days=age_days)
        (root / "version").write_text(json.dumps(
            {"VulnerabilityDB": {"UpdatedAt": updated.strftime("%Y-%m-%dT%H:%M:%S.123456789Z")}}))

    database(0)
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
        return run(root / "bin/scan-container", "--offline", "--lock-only", error=error)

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

    # Findings that do not block are counted, never reported as a bare "clean".
    for severity in ("MEDIUM", "LOW", "UNKNOWN"):
        output = scan(Severity=severity).stdout
        assert f"{severity.lower()}=1" in output and " clean" not in output, output
    output = scan().stdout
    assert "excepted=1" in output and "medium=0" in output and "low=0" in output, output

    # An offline database has no freshness guarantee: say so when it is old.
    result = scan()
    assert "warning:" not in result.stderr, result.stderr
    database(30)
    result = scan()
    assert "warning: offline vulnerability database is 30 days old" in result.stderr, result.stderr
    (root / "version").write_text("{}")
    result = scan()
    assert "warning: cannot determine the age" in result.stderr, result.stderr
    database(0)

    run(root / "bin/scan-container", "--include-builder", "--lock-only", error="unknown option")

    # A minimal unsigned release bundle: OCI archive, SBOM, provenance, checksums.
    bundle = root / "bundle"
    bundle.mkdir()
    base = bundle / "ucum-1.2.3-linux-amd64"
    oci_tar, sbom_file, prov_file, sha_file = (
        Path(f"{base}{suffix}") for suffix in
        (".oci.tar", ".sbom.cdx.json", ".provenance.intoto.json", ".sha256"))
    blobs = {}

    def blob(data):
        digest = sha256(data).hexdigest()
        blobs[f"blobs/sha256/{digest}"] = data
        return f"sha256:{digest}"

    manifest_digest = blob(json.dumps(
        {"config": {"digest": blob(b"config")}, "layers": [{"digest": blob(b"layer")}]}).encode())
    blobs["index.json"] = json.dumps({"manifests": [{"digest": manifest_digest}]}).encode()
    with tarfile.open(oci_tar, "w") as out:
        for name, data in blobs.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            out.addfile(info, io.BytesIO(data))
    components = [{"name": p["Name"], "version": "1.0.0"} for p in packages]
    components.append({"name": "musl", "version": "1.1.0", "purl": "pkg:generic/musl@1.1.0"})
    sbom_file.write_text(json.dumps({"bomFormat": "CycloneDX", "components": components}))
    subjects = [{"name": f.name, "digest": {"sha256": sha256(f.read_bytes()).hexdigest()}}
                for f in (oci_tar, sbom_file)]
    subjects.append({"name": "localhost/ucum", "digest": {"sha256": manifest_digest[7:]}})
    prov_file.write_text(json.dumps({
        "_type": "https://in-toto.io/Statement/v1",
        "predicateType": "https://slsa.dev/provenance/v1",
        "subject": subjects,
        "predicate": {"buildDefinition": {
            "externalParameters": {"architecture": "amd64"},
            "resolvedDependencies": [{"uri": "file://Containerfile"}]}},
    }))
    sha_file.write_text("".join(
        f"{sha256(f.read_bytes()).hexdigest()}  {f.name}\n" for f in (oci_tar, sbom_file, prov_file)))

    # The SBOM scan must name the components Trivy does not report.
    (root / "container/vulnerability-exceptions.json").write_text(
        json.dumps({"schemaVersion": 1, "exceptions": []}))
    (root / "report").write_text(json.dumps({"Results": [{"Type": "cargo", "Packages": [
        {"Name": p["Name"], "Version": "1.0.0"} for p in packages]}]}))
    output = run(root / "bin/scan-container", "--offline", oci_tar).stdout
    assert "not covered by vulnerability scanning: musl 1.1.0\n" in output, output

    # Naming trusted signers means signatures are required.
    env.pop("CONTAINER_ALLOWED_SIGNERS", None)
    verify = [root / "bin/verify-container"]
    signers = root / "allowed_signers"
    signers.write_text("")
    run(*verify, oci_tar)
    run(*verify, "--trusted-signers", signers, oci_tar, error="missing signature file")
    run(*verify, oci_tar, error="missing signature file", CONTAINER_ALLOWED_SIGNERS=str(signers))
    run(*verify, "--trusted-signers", root / "absent", oci_tar, error="missing signature file")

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
