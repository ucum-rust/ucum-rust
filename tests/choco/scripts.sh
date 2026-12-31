#!/bin/sh
# Exercise the Chocolatey packaging, testing, and publishing scripts offline
# on Unix with disposable mocks.
set -eu

work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-choco-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir "$work/bin"
cp bin/make-choco bin/test-choco bin/publish-choco bin/workspace-version \
    bin/release-checksums.sh "$work/bin/"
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

cat >bin/choco <<'EOF'
#!/bin/sh
set -eu
echo "$*" >>calls
case "$1" in
    pack)
        test "$2" = "target/choco/ucum/ucum.nuspec"
        test "$3" = "--output-directory"
        test "$4" = "target/choco"
        test -s "$2"
        printf 'fake-nupkg-%s\n' "$version" >"$4/ucum.$version.nupkg"
        ;;
    install)
        test "$2" = "ucum"
        test "$3" = "--version"
        test "$4" = "$version"
        test "$5" = "--source"
        if [ "${expect_source:-}" != "" ]; then
            test "$6" = "$expect_source"
        fi
        mkdir -p "$ChocolateyInstall/bin" "$ChocolateyInstall/lib/ucum/tools/ucum/ucum-$version-x86_64-pc-windows-msvc/LICENSES"
        cp fake-ucum "$ChocolateyInstall/bin/ucum.exe"
        for f in LICENSE.md LICENSE-APACHE LICENSE-MIT UCUM-LICENSE.md THIRD-PARTY-NOTICES.md; do
            touch "$ChocolateyInstall/lib/ucum/tools/ucum/ucum-$version-x86_64-pc-windows-msvc/$f"
        done
        ;;
    uninstall)
        test "$2" = "ucum"
        rm -f "$ChocolateyInstall/bin/ucum.exe"
        rm -rf "$ChocolateyInstall/lib/ucum"
        ;;
    push)
        test "$2" = "target/choco/ucum.$version.nupkg"
        test "$3" = "--source"
        test "$5" = "--api-key"
        test "$6" = "$CHOCOLATEY_API_KEY"
        printf '%s -> %s\n' "$2" "$4" >pushed
        ;;
    *)
        exit 1
        ;;
esac
EOF

cat >bin/curl <<'EOF'
#!/bin/sh
set -eu
if [ "${curl_fail:-0}" = "1" ]; then
    exit 22
fi
printf '<entry><m:properties><d:Id>ucum</d:Id><d:Version>%s</d:Version></m:properties></entry>\n' \
    "${catalog_version:-$version}"
EOF

cat >fake-ucum <<'EOF'
#!/bin/sh
case "$*" in
    --version) printf 'ucum %s (test)\r\n' "${reported:-$version}" ;;
    "convert 1 [in_i] cm") printf '2.54\r\n'; exit "${conversion_status:-0}" ;;
    *) exit 1 ;;
esac
EOF

chmod +x bin/gh bin/cygpath bin/choco bin/curl fake-ucum

mkdir sums
x64=sums/ucum-$version-x86_64-pc-windows-msvc.zip.sha256
arm=sums/ucum-$version-aarch64-pc-windows-msvc.zip.sha256
x64_hex=$(printf '%063dA' 1)
x64_lower=$(printf '%063da' 1)
arm_lower=$(printf '%064d' 2)
printf '%s\r\n' "$x64_hex" >"$x64"
printf '%s\n' "$arm_lower" >"$arm"

# Test release generation and XML / PowerShell contents.
bin/make-choco --release "$tag"
nuspec=target/choco/ucum/ucum.nuspec
install_ps1=target/choco/ucum/tools/chocolateyInstall.ps1
grep -Fq "<id>ucum</id>" "$nuspec"
grep -Fq "<version>$version</version>" "$nuspec"
grep -Fq "<licenseUrl>https://github.com/ucum-rust/ucum-rust/blob/v$version/LICENSE.md</licenseUrl>" "$nuspec"
grep -Fq "<packageSourceUrl>https://github.com/ucum-rust/ucum-rust/tree/v$version</packageSourceUrl>" "$nuspec"
grep -Fq '<file src="tools/**" target="tools" />' "$nuspec"
grep -Fq "\$x64Checksum = '$x64_lower'" "$install_ps1"
grep -Fq "\$arm64Checksum = '$arm_lower'" "$install_ps1"
grep -Fq "ucum-$version-x86_64-pc-windows-msvc.zip" "$install_ps1"
grep -Fq "ucum-$version-aarch64-pc-windows-msvc.zip" "$install_ps1"

# Reject bad checksums without clobbering existing package files.
cp "$install_ps1" before
printf '%032d\n%032d\n' 1 2 >"$arm"
reject bin/make-choco sums
printf '%s\n' "$arm_lower" >"$arm"
printf '%063dx\n' 1 >"$x64"
reject bin/make-choco sums
cmp before "$install_ps1"
printf '%s\n' "$x64_lower" >"$x64"

# Test --pack.
bin/make-choco --pack sums
test -s "target/choco/ucum.$version.nupkg"
grep -Fq "pack target/choco/ucum/ucum.nuspec --output-directory target/choco" calls

# Test bin/test-choco (local, catalog, arm64).
export ChocolateyInstall="$work/Chocolatey"
mkdir -p "$ChocolateyInstall/bin"
: >calls
reject bin/test-choco local v0.invalid
test ! -s calls

expect_source="$(pwd)/target/choco" bin/test-choco local "$tag"
test ! -e "$ChocolateyInstall/bin/ucum.exe"

# Refuse to run when ucum is already installed.
cp fake-ucum "$ChocolateyInstall/bin/ucum.exe"
before_calls=$(wc -l <calls)
reject bin/test-choco local "$tag"
test "$(wc -l <calls)" -eq "$before_calls"
rm -f "$ChocolateyInstall/bin/ucum.exe"

expect_source="https://community.chocolatey.org/api/v2/" bin/test-choco catalog "$tag"
test ! -e "$ChocolateyInstall/bin/ucum.exe"

# Test arm64 mode and failure paths.
arm_dir="target/out/ucum-$version-aarch64-pc-windows-msvc"
mkdir -p "$arm_dir/LICENSES"
cp fake-ucum "$arm_dir/ucum.exe"
for f in LICENSE.md LICENSE-APACHE LICENSE-MIT UCUM-LICENSE.md THIRD-PARTY-NOTICES.md; do
    touch "$arm_dir/$f"
done
bin/test-choco arm64 "$tag"

reject env reported="${version}0" bin/test-choco arm64 "$tag"
reject env conversion_status=1 bin/test-choco arm64 "$tag"
rm -f "$arm_dir/UCUM-LICENSE.md"
reject bin/test-choco arm64 "$tag"

# Test bin/publish-choco.
reject bin/publish-choco --typo
reject bin/publish-choco v0.invalid
unset CHOCOLATEY_API_KEY || true
reject bin/publish-choco "$tag"

# Writing the package files again discards a package packed from older ones.
printf 'stale\n' >"target/choco/ucum.$version.nupkg"
bin/make-choco --release "$tag"
test ! -e "target/choco/ucum.$version.nupkg"

# Push existing .nupkg, and auto-pack when .nupkg is missing.
rm -f "target/choco/ucum.$version.nupkg"
CHOCOLATEY_API_KEY=test-key bin/publish-choco "$tag"
test -s "target/choco/ucum.$version.nupkg"
test "$(cat pushed)" = "target/choco/ucum.$version.nupkg -> https://push.chocolatey.org/"

CHOCOLATEY_API_KEY=test-key bin/publish-choco --source https://custom.example/push "$tag"
test "$(cat pushed)" = "target/choco/ucum.$version.nupkg -> https://custom.example/push"

# Reject mismatched version in nuspec.
sed "s|<version>$version</version>|<version>0.0.0</version>|" "$nuspec" >"$nuspec.tmp"
mv "$nuspec.tmp" "$nuspec"
reject env CHOCOLATEY_API_KEY=test-key bin/publish-choco "$tag"

# Test --check against mocked catalog API.
bin/publish-choco --check "$tag"
reject env catalog_version=0.0.0 bin/publish-choco --check "$tag"
reject env curl_fail=1 bin/publish-choco --check "$tag"

echo "Chocolatey release checks passed"
