"""Compare the local zot response and every member with verified OCI archives."""

from hashlib import sha256
import json
import subprocess
import sys
import tarfile


def fetch(url):
    return subprocess.check_output([
        "curl", "-fsS", "-H",
        "Accept: application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json",
        url,
    ])


def digest(body):
    return "sha256:" + sha256(body).hexdigest()


def check(url, tag, archives):
    expected = []
    for path in archives:
        with tarfile.open(path) as archive:
            manifest, = json.load(archive.extractfile("index.json"))["manifests"]
            expected.append(manifest["digest"])
    body = fetch(f"{url}/{tag}")
    if len(expected) == 1:
        served = [digest(body)]
    else:
        served = [m["digest"] for m in json.loads(body)["manifests"]]
    if sorted(served) != sorted(expected):
        raise SystemExit(f"error: zot digest mismatch (expected {expected}, got {served})")
    if len(expected) > 1:
        for member in served:
            if digest(fetch(f"{url}/{member}")) != member:
                raise SystemExit(f"error: zot served incorrect manifest for {member}")
    print(f"ok: zot manifest digests match {len(expected)} verified OCI archive(s)")


if __name__ == "__main__":
    check(sys.argv[1], sys.argv[2], sys.argv[3:])
