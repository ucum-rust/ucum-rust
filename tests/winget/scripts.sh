#!/bin/sh
# Exercise the release scripts offline on Unix with disposable WinGet links.
set -eu
work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-winget-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir "$work/bin"
cp bin/make-winget bin/test-winget bin/workspace-version bin/release-checksums.sh "$work/bin/"
cp Cargo.toml "$work/"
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
    "release view v$version") echo 2025-01-02 ;;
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
cat >bin/winget <<'EOF'
#!/bin/sh
set -eu
echo "$*" >>calls
case "$*" in
    "settings --enable LocalManifestFiles") exit 0 ;;
    "install --manifest target/winget/manifests/u/ucum-rust/ucum/$version "*)
        test -s "target/winget/manifests/u/ucum-rust/ucum/$version/ucum-rust.ucum.installer.yaml" ;;
    "install --exact --id ucum-rust.ucum --version $version --source winget "*) ;;
    *) exit 1 ;;
esac
cp fake-ucum "$link"
EOF
cat >fake-ucum <<'EOF'
#!/bin/sh
case "$*" in
    --version) printf 'ucum %s (test)\r\n' "${reported:-$version}" ;;
    "convert 1 [in_i] cm") printf '2.54\r\n'; exit "${conversion_status:-0}" ;;
    *) exit 1 ;;
esac
EOF
chmod +x bin/gh bin/cygpath bin/winget fake-ucum

mkdir sums
x64=sums/ucum-$version-x86_64-pc-windows-msvc.zip.sha256
arm=sums/ucum-$version-aarch64-pc-windows-msvc.zip.sha256
printf '%064d\r\n' 1 >"$x64"
printf '%064d\n' 2 >"$arm"
bin/make-winget --release "$tag"
manifest=target/winget/manifests/u/ucum-rust/ucum/$version/ucum-rust.ucum.installer.yaml
grep -qx 'ReleaseDate: 2025-01-02' "$manifest"
cp "$manifest" before
printf '%032d\n%032d\n' 1 2 >"$arm"
reject bin/make-winget sums
printf '%064d\n' 2 >"$arm"
printf '%063dx\n' 1 >"$x64"
reject bin/make-winget sums
cmp before "$manifest"

export LOCALAPPDATA="$work/Local AppData" PROGRAMFILES="$work/Program Files"
user="$LOCALAPPDATA/Microsoft/WinGet/Links"
machine="$PROGRAMFILES/WinGet/Links"
arm_dir=target/out/ucum-$version-aarch64-pc-windows-msvc
mkdir -p "$user" "$machine" "$arm_dir"
export link="$machine/ucum.exe"
reject bin/test-winget catalog v0.invalid
test ! -e calls
bin/test-winget catalog "$tag"
test "$(wc -l <calls)" -eq 1
reject bin/test-winget catalog "$tag"
test "$(wc -l <calls)" -eq 1
mv "$link" "$arm_dir/ucum.exe"
link="$user/ucum.exe"
bin/test-winget manifest "$tag"
grep -qx 'settings --enable LocalManifestFiles' calls
bin/test-winget arm64 "$tag"
reported=${version}0
export reported
reject bin/test-winget arm64 "$tag"
unset reported
export conversion_status=1
reject bin/test-winget arm64 "$tag"
echo "WinGet release checks passed"
