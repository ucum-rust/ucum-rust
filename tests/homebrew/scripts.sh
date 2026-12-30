#!/bin/sh
# Exercise Homebrew publication offline. No real release or tap writes.
set -eu
work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-homebrew-test.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir -p "$work/bin" "$work/target/bottles" "$work/homebrew-tap/Formula" "$work/sums"
cp bin/make-bottles bin/make-formula bin/publish-bottles bin/release-checksums.sh bin/workspace-version "$work/bin/"
cp Cargo.toml Makefile "$work"
cd "$work"
export PATH="$work/bin:$PATH"
. bin/release-checksums.sh
version=$(bin/workspace-version)
export version
formula=homebrew-tap/Formula/ucum.rb

reject() {
    if "$@" >log 2>&1; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}

cat >bin/gh <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    api)
        if [ "${FAIL_LIST:-}" = 1 ]; then exit 1; fi
        if [ -d remote ]; then echo "ucum-$version"; fi ;;
    release)
        if [ "$2" = download ]; then
            test "$3" = "v$version"
            test "$4" = "--repo"
            test "$5" = "ucum-rust/ucum-rust"
            test "$7" = "ucum-$version-*.tar.gz"
            test "$9" = "ucum-$version-*.tar.gz.sha256"
            cp sums/* "${11}/"
            exit 0
        fi
        touch attempted
        test "$2" = create
        test "$3" = "ucum-$version"
        shift 3
        mkdir remote
        while [ "$1" != -R ]; do
            cp "$1" remote/
            shift
        done ;;
    *) exit 1 ;;
esac
EOF
cat >bin/curl <<'EOF'
#!/bin/sh
set -eu
cp "remote/${4##*/}" "$3"
# Even a download returning all the bytes can report a transfer error.
if [ "${FAIL_DOWNLOAD:-}" = 1 ]; then exit 18; fi
EOF
chmod +x bin/gh bin/curl

for triple in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-musl x86_64-unknown-linux-musl; do
    name="ucum-$version-$triple"
    mkdir -p "$name/LICENSES"
    echo "$triple" >"$name/ucum"
    touch "$name/UCUM-LICENSE.md" "$name/THIRD-PARTY-NOTICES.md" "$name/README.md"
    file="sums/$name.tar.gz"
    tar -czf "$file" "$name"
    release_sha256 "$file" >"$file.sha256"
done

# A generator can fail after writing some output. Preserve the installed formula.
echo previous >"$formula"
mv bin/make-formula bin/generator
cat >bin/make-formula <<'EOF'
#!/bin/sh
if [ "$#" -eq 2 ]; then echo partial; exit 17; fi
exec bin/generator "$@"
EOF
chmod +x bin/make-formula
reject make formula
test "$(cat target/bottles/ucum.rb)" = partial
test "$(cat "$formula")" = previous
mv bin/generator bin/make-formula
make formula
file="target/bottles/ucum-$version.x86_64_linux.bottle.tar.gz"
echo stale >target/bottles/old.bottle.tar.gz

cp "$formula" original
echo invalid >"$file.sha256"
reject bin/make-formula sums target/bottles
release_sha256 "$file" >"$file.sha256"
printf '%032d\n%032d\n' 1 2 >"sums/ucum-$version-$triple.tar.gz.sha256"
reject bin/make-formula sums target/bottles

reject bin/publish-bottles --typo
reject env FAIL_LIST=1 bin/publish-bottles
sed 's|/download/ucum-|/download/ucum-older-|' original >"$formula"
reject bin/publish-bottles
cp original "$formula"
cp "$file" saved
echo wrong >"$file"
reject bin/publish-bottles
test ! -e attempted
mv saved "$file"

bin/publish-bottles
test ! -e remote/old.bottle.tar.gz
mv attempted first
mv target/bottles local
bin/publish-bottles
bin/publish-bottles --check
reject env FAIL_DOWNLOAD=1 bin/publish-bottles --check

# Both subtree targets must stop before git push if the source commit is
# empty (a deletion refspec) or the split failed after writing output.
cat >bin/git <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    diff|fetch) exit 0 ;;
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
for target in publish publish-homebrew; do
    for mode in empty failed; do
        reject env SPLIT="$mode" make "$target" PAGES_REMOTE=./pages TAP_REPO=./tap
        test ! -e pushed
    done
    SPLIT=ok make "$target" PAGES_REMOTE=./pages TAP_REPO=./tap
    case "$target" in
        publish) test "$(cat pushed)" = 'push ./pages abc123:refs/heads/main --force-with-lease' ;;
        publish-homebrew) test "$(cat pushed)" = 'push ./tap abc123:refs/heads/main' ;;
    esac
    mv pushed "$target.log"
done

echo changed >"remote/${file##*/}"
reject bin/publish-bottles --check
test ! -e attempted
echo "Homebrew release checks passed"
