#!/bin/sh
# Exercise the Scoop manifest, installation, and bucket publishing scripts
# offline on Unix with disposable mocks.
set -eu

work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-scoop-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir -p "$work/bin" "$work/scoop-bucket/bucket"
cp bin/make-scoop bin/test-scoop bin/workspace-version bin/release-checksums.sh "$work/bin/"
cp Cargo.toml Makefile "$work/"
# The committed manifest holds real checksums after a release; the tests start
# from placeholders.
sed 's/"hash": "[0-9a-f]\{64\}"/"hash": "0000000000000000000000000000000000000000000000000000000000000000"/' \
    scoop-bucket/bucket/ucum.json >"$work/scoop-bucket/bucket/ucum.json"
cd "$work"
export PATH="$work/bin:/usr/bin:/bin"
version=$(bin/workspace-version)
tag=v$version
export version

reject() {
    if "$@" >log 2>&1; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}

cat >bin/gh <<'EOF'
#!/bin/sh
set -eu
case "$1 $2 $3" in
    "release download v$version")
        test "$7" = "ucum-$version-*-windows-msvc.zip.sha256"
        cp sums/* "$9/" ;;
    *) exit 1 ;;
esac
EOF

cat >bin/cygpath <<'EOF'
#!/bin/sh
echo "$2"
EOF

cat >bin/scoop <<'EOF'
#!/bin/sh
set -eu
echo "$*" >>calls
case "$1" in
    bucket)
        test "$2" = "add"
        test "$3" = "ucum-rust"
        test "$4" = "https://github.com/ucum-rust/scoop-bucket"
        ;;
    install)
        if [ "${expect_install:-}" != "" ]; then
            test "$2" = "$expect_install"
        fi
        mkdir -p "$SCOOP/shims" "$SCOOP/apps/ucum/current/LICENSES"
        cp fake-ucum "$SCOOP/shims/ucum.exe"
        for f in LICENSE.md LICENSE-APACHE LICENSE-MIT UCUM-LICENSE.md THIRD-PARTY-NOTICES.md; do
            touch "$SCOOP/apps/ucum/current/$f"
        done
        ;;
    uninstall)
        test "$2" = "ucum"
        rm -f "$SCOOP/shims/ucum.exe"
        rm -rf "$SCOOP/apps/ucum"
        ;;
    *)
        exit 1
        ;;
esac
EOF

cat >fake-ucum <<'EOF'
#!/bin/sh
case "$*" in
    --version) printf 'ucum %s (test)\r\n' "${reported:-$version}" ;;
    "convert 1 [in_i] cm") printf '2.54\r\n'; exit "${conversion_status:-0}" ;;
    *) exit 1 ;;
esac
EOF

chmod +x bin/gh bin/cygpath bin/scoop fake-ucum

mkdir sums
x64=sums/ucum-$version-x86_64-pc-windows-msvc.zip.sha256
arm=sums/ucum-$version-aarch64-pc-windows-msvc.zip.sha256
x64_hex=$(printf '%063dA' 1)
x64_lower=$(printf '%063da' 1)
arm_lower=$(printf '%064d' 2)
printf '%s\r\n' "$x64_hex" >"$x64"
printf '%s\n' "$arm_lower" >"$arm"

# Test release generation and JSON structure.
bin/make-scoop --release "$tag"
manifest=target/scoop/ucum.json
test -s "$manifest"
grep -Fq "\"version\": \"$version\"" "$manifest"
grep -Fq "\"hash\": \"$x64_lower\"" "$manifest"
grep -Fq "\"hash\": \"$arm_lower\"" "$manifest"
grep -Fq "\"extract_dir\": \"ucum-$version-x86_64-pc-windows-msvc\"" "$manifest"
grep -Fq "\"extract_dir\": \"ucum-$version-aarch64-pc-windows-msvc\"" "$manifest"
grep -Fq '"bin": "ucum.exe"' "$manifest"
if command -v python3 >/dev/null 2>&1; then
    python3 - "$manifest" "$version" "$x64_lower" "$arm_lower" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1], encoding="utf-8"))
ver, x64_h, arm_h = sys.argv[2], sys.argv[3], sys.argv[4]
assert doc["version"] == ver
assert doc["bin"] == "ucum.exe"
assert doc["architecture"]["64bit"]["hash"] == x64_h
assert doc["architecture"]["arm64"]["hash"] == arm_h
assert doc["checkver"]["github"] == "https://github.com/ucum-rust/ucum-rust"
assert doc["autoupdate"]["architecture"]["64bit"]["hash"]["url"] == "$url.sha256"
assert doc["autoupdate"]["architecture"]["arm64"]["hash"]["url"] == "$url.sha256"
PY
fi

# Reject bad checksums without clobbering the previous manifest.
cp "$manifest" before
printf '%032d\n%032d\n' 1 2 >"$arm"
reject bin/make-scoop sums
printf '%s\n' "$arm_lower" >"$arm"
printf '%063dx\n' 1 >"$x64"
reject bin/make-scoop sums
cmp before "$manifest"
printf '%s\n' "$x64_lower" >"$x64"

# Test bin/test-scoop (local, bucket, arm64).
export SCOOP="$work/scoop"
mkdir -p "$SCOOP/shims"
: >calls
reject bin/test-scoop local v0.invalid
test ! -s calls

expect_install="$(pwd)/target/scoop/ucum.json" bin/test-scoop local "$tag"
test ! -e "$SCOOP/shims/ucum.exe"

# Refuse to run when ucum is already installed.
cp fake-ucum "$SCOOP/shims/ucum.exe"
before_calls=$(wc -l <calls)
reject bin/test-scoop local "$tag"
test "$(wc -l <calls)" -eq "$before_calls"
rm -f "$SCOOP/shims/ucum.exe"

expect_install="ucum-rust/ucum" bin/test-scoop bucket "$tag"
test ! -e "$SCOOP/shims/ucum.exe"

# Test arm64 mode and failure paths.
arm_dir="target/out/ucum-$version-aarch64-pc-windows-msvc"
mkdir -p "$arm_dir/LICENSES"
cp fake-ucum "$arm_dir/ucum.exe"
for f in LICENSE.md LICENSE-APACHE LICENSE-MIT UCUM-LICENSE.md THIRD-PARTY-NOTICES.md; do
    touch "$arm_dir/$f"
done
bin/test-scoop arm64 "$tag"

reject env reported="${version}0" bin/test-scoop arm64 "$tag"
reject env conversion_status=1 bin/test-scoop arm64 "$tag"
rm -f "$arm_dir/UCUM-LICENSE.md"
reject bin/test-scoop arm64 "$tag"

# Test make scoop and make publish-scoop subtree safety checks.
cat >bin/git <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    diff) exit 0 ;;
    subtree)
        test "$2" = split
        if [ "$SPLIT" = empty ]; then exit 0; fi
        echo abc123
        test "$SPLIT" = ok ;;
    push) echo "$*" >pushed ;;
    *) exit 2 ;;
esac
EOF
chmod +x bin/git

# Placeholder checksums in scoop-bucket/bucket/ucum.json must be rejected.
reject env SPLIT=ok make publish-scoop SCOOP_REPO=./scoop-remote
test ! -e pushed

# Populate scoop-bucket/bucket/ucum.json via `make scoop`.
make scoop
grep -Fq "\"hash\": \"$x64_lower\"" scoop-bucket/bucket/ucum.json
grep -Fq "\"hash\": \"$arm_lower\"" scoop-bucket/bucket/ucum.json

# Mismatched version must be rejected.
sed "s|\"version\": \"$version\"|\"version\": \"0.0.0\"|" scoop-bucket/bucket/ucum.json >tmp.json
cp scoop-bucket/bucket/ucum.json saved.json
mv tmp.json scoop-bucket/bucket/ucum.json
reject env SPLIT=ok make publish-scoop SCOOP_REPO=./scoop-remote
test ! -e pushed
mv saved.json scoop-bucket/bucket/ucum.json

# Empty or failed subtree split must never call git push.
for mode in empty failed; do
    reject env SPLIT="$mode" make publish-scoop SCOOP_REPO=./scoop-remote
    test ! -e pushed
done

SPLIT=ok make publish-scoop SCOOP_REPO=./scoop-remote
test "$(cat pushed)" = 'push ./scoop-remote abc123:refs/heads/main'

echo "Scoop release checks passed"
