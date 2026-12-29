#!/bin/sh
# Offline Debian packaging checks. Only the package tests need dpkg-deb.
set -eu
work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-deb-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir -p "$work/bin" "$work/vendor/example-1.0.0"
export PATH="$work/bin:$PATH" CARGO_VENDOR_DIR="$work/vendor" CARGO_NET_OFFLINE=true
echo "fixture license" >"$work/vendor/example-1.0.0/LICENSE-MIT"
cat >"$work/bin/cargo" <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    tree)
        echo "example v1.0.0"
        if [ "${PARTIAL:-0}" = 1 ]; then exit 27; fi
        case "$*" in
            *aarch64-unknown-linux-gnu*) echo arm >>"$CARGO_VENDOR_DIR/targets" ;;
            *x86_64-unknown-linux-gnu*) echo intel >>"$CARGO_VENDOR_DIR/targets" ;;
        esac ;;
    build)
        while [ "$1" != --target ]; do shift; done
        mkdir -p "target/$2/release"
        echo "$2" >"target/$2/release/ucum" ;;
    *) exit 2 ;;
esac
EOF
chmod +x "$work/bin/cargo"

reject() {
    if "$@" >"$work/error" 2>&1; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}

# A failing cargo tree may print a valid prefix. Never ship just that prefix.
triple=x86_64-unknown-linux-musl
reject env PARTIAL=1 bin/make-third-party-notices "$triple"
MAKE_CONTAINER_SBOM_LOCKFILE_ONLY=1 bin/make-container-sbom "$triple" >"$work/complete"
MAKE_CONTAINER_SBOM_LOCKFILE_ONLY=0 PARTIAL=1 bin/make-container-sbom "$triple" >"$work/fallback"
cmp "$work/complete" "$work/fallback"

cp bin/check-deb bin/make-deb bin/make-third-party-notices bin/workspace-version "$work/bin/"
cp -R LICENSES LICENSE.md LICENSE-APACHE LICENSE-MIT Cargo.toml "$work/"
mkdir -p "$work/ucum-core/data" "$work/ucum-cli"
cp ucum-core/data/UCUM-LICENSE.md "$work/ucum-core/data/"
cp ucum-cli/README.md "$work/ucum-cli/"
cd "$work"
bin/make-third-party-notices x86_64-unknown-linux-gnu >ucum-cli/THIRD-PARTY-NOTICES.md
: >vendor/targets
bin/check-deb --apt-notices
grep -Fxq intel vendor/targets
grep -Fxq arm vendor/targets
echo stale >>ucum-cli/THIRD-PARTY-NOTICES.md
reject bin/check-deb --apt-notices
grep -Fq 'regenerate' error

if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "Debian notice checks passed. Skipped package builds (dpkg-deb unavailable)."
    exit 0
fi

bin/make-deb
version=$(bin/workspace-version)
deb="target/debian/ucum_$version-1_amd64.deb"
reject bin/check-deb release arm64 "$deb"
grep -Fq Architecture error

dpkg-deb --raw-extract "$deb" unpacked
echo wrong >unpacked/usr/share/doc/ucum/LICENSES/mit/index.md
dpkg-deb --root-owner-group --build unpacked changed.deb
reject bin/check-deb release amd64 changed.deb
grep -Fq LICENSES/mit/index.md error

cp "$deb" original
reject env PARTIAL=1 bin/make-deb amd64
cmp original "$deb"
echo "Debian package checks passed"
