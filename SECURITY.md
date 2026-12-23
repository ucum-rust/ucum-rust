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

Each release file has a SHA-256 checksum next to it and a build provenance
attestation:

```sh
gh attestation verify FILE --repo ucum-rust/ucum-rust
```
