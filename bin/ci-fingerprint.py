"""Fingerprint a pre-push check using the index and any worktree differences."""

import hashlib
import os
import stat
import subprocess
import sys


def git(*args):
    return subprocess.check_output(["git", *args])


def fingerprint():
    digest = hashlib.sha256()

    def record(data):
        digest.update(len(data).to_bytes(8, "big"))
        digest.update(data)

    for option in sys.argv[1:]:
        record(os.fsencode(option))
    record(git("rev-parse", "--verify", "HEAD"))
    record(git("ls-files", "--stage", "-z"))

    # Git already has the contents and modes of unchanged files in the index.
    # Use raw paths so quotes, newlines and non-ASCII names survive intact.
    paths = git("ls-files", "-z", "--modified", "--others", "--exclude-standard")
    for path in paths.split(b"\0"):
        if not path:
            continue
        record(path)
        try:
            mode = os.lstat(path).st_mode
        except FileNotFoundError:
            record(b"deleted")
            continue
        record(str(mode).encode())
        if stat.S_ISLNK(mode):
            record(os.readlink(path))
        elif stat.S_ISREG(mode):
            content = hashlib.sha256()
            with open(path, "rb") as source:
                for chunk in iter(lambda: source.read(65536), b""):
                    content.update(chunk)
            record(content.digest())
        else:
            raise OSError(f"cannot fingerprint {os.fsdecode(path)!r}")
    return digest.hexdigest()


if __name__ == "__main__":
    try:
        print(fingerprint())
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"pre-push: cache unavailable: {error}")
