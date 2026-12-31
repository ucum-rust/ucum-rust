# Security policy

## Report a vulnerability

Please report it privately, not in a public issue:
[report a vulnerability](https://github.com/ucum-rust/ucum-rust/security/advisories/new)
on GitHub. Say which version you use, and how to reproduce the problem.

These are vulnerabilities, for example:

- An input that makes a library function or the `ucum` command panic, hang, or
  use far more memory than the input's size explains.
- A release file or crate that does not match this repository's source.

A wrong conversion is serious too, but it is a bug: please open a
[public issue](https://github.com/ucum-rust/ucum-rust/issues), so that others who
rely on the result can see it.

## Supported versions

Fixes go into the newest release only.

## Check a download

The files that the release workflow attaches to a release have a build
provenance attestation:

```sh
gh attestation verify FILE --repo ucum-rust/ucum-rust
```

Releases are not signed with a project key: the attestation is the check of
where a file was built.

Releases after 0.4.6 also attach `SHA256SUMS`, which lists every release file,
and their install scripts refuse an archive whose checksum differs (the shell
script needs `sha256sum` to check, and says so when it skips the check).

Release 0.4.6 and earlier have checksum files for the archives only, and their
install scripts do not check what they download. Some files of earlier releases
were uploaded by hand and have no attestation.
