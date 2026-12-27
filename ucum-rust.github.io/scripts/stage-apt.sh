#!/bin/sh
# Verify a flat signed Debian/Ubuntu apt repository and optionally stage the
# release .deb files referenced in its signed Packages index.
#
# Usage:
#   sh scripts/stage-apt.sh --verify-only <apt-dir>
#   sh scripts/stage-apt.sh <apt-dir> [--debs-dir <dir>]
#
# Environment:
#   APT_EXPECTED_FPR      Expected OpenPGP key fingerprint
#                         (default: 82BF111F447042D14B08AF68D2724C1A0E3153FD).
#   APT_RELEASE_BASE_URL  Base URL for GitHub release downloads
#                         (default: https://github.com/ucum-rust/ucum-rust/releases/download).
#
# Needs: gpg, gpgv, gzip, awk, sed, cmp, wc, and sha256sum or shasum
#        (plus curl when downloading .deb files without --debs-dir).

set -eu

DEFAULT_FPR=82BF111F447042D14B08AF68D2724C1A0E3153FD
DEFAULT_BASE_URL=https://github.com/ucum-rust/ucum-rust/releases/download

usage() {
    echo "usage: sh scripts/stage-apt.sh --verify-only <apt-dir>" >&2
    echo "       sh scripts/stage-apt.sh <apt-dir> [--debs-dir <dir>]" >&2
    exit 2
}

verify_only=0
apt_dir=""
debs_dir=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --verify-only)
            verify_only=1
            ;;
        --debs-dir)
            [ "$#" -ge 2 ] || usage
            shift
            debs_dir=$1
            ;;
        --debs-dir=*)
            debs_dir=${1#--debs-dir=}
            [ -n "$debs_dir" ] || usage
            ;;
        -h | --help)
            sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        -*)
            usage
            ;;
        *)
            [ -z "$apt_dir" ] || usage
            apt_dir=$1
            ;;
    esac
    shift
done

[ -n "$apt_dir" ] || usage
if [ "$verify_only" -eq 1 ] && [ -n "$debs_dir" ]; then
    usage
fi

expected_fpr=$(printf '%s' "${APT_EXPECTED_FPR:-$DEFAULT_FPR}" | tr -d '[:space:]' | tr 'a-f' 'A-F')
case "$expected_fpr" in
    *[!0-9A-F]* | "")
        echo "error: APT_EXPECTED_FPR must be a 40-character hex fingerprint" >&2
        exit 2
        ;;
esac
if [ "${#expected_fpr}" -ne 40 ]; then
    echo "error: APT_EXPECTED_FPR must be a 40-character hex fingerprint" >&2
    exit 2
fi

base_url=${APT_RELEASE_BASE_URL:-$DEFAULT_BASE_URL}
base_url=${base_url%/}

for cmd in gpg gpgv gzip awk sed cmp wc; do
    command -v "$cmd" >/dev/null 2>&1 || { echo "error: required command not found: $cmd" >&2; exit 1; }
done

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        echo "error: neither sha256sum nor shasum found" >&2
        exit 1
    fi
}

[ -d "$apt_dir" ] || { echo "error: apt directory does not exist: $apt_dir" >&2; exit 1; }
apt_dir_abs=$(cd "$apt_dir" && pwd)

debs_dir_abs=""
if [ -n "$debs_dir" ]; then
    [ -d "$debs_dir" ] || { echo "error: debs directory does not exist: $debs_dir" >&2; exit 1; }
    debs_dir_abs=$(cd "$debs_dir" && pwd)
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/ucum-stage-apt.XXXXXX")
tmp_gpg=$(mktemp -d "${TMPDIR:-/tmp}/ucum-gpgv.XXXXXX")
chmod 700 "$tmp_gpg"
trap 'rm -rf "$work" "$tmp_gpg"' EXIT HUP INT TERM

# 1. Required metadata files exist and are non-empty.
for f in Release InRelease Release.gpg Packages Packages.gz ucum-rust.gpg; do
    [ -s "$apt_dir_abs/$f" ] || { echo "error: missing or empty apt file: $apt_dir_abs/$f" >&2; exit 1; }
done

# 2. Packages.gz decompresses byte-for-byte to Packages.
gzip -dc "$apt_dir_abs/Packages.gz" > "$work/Packages.unpacked"
cmp -s "$work/Packages.unpacked" "$apt_dir_abs/Packages" || {
    echo "error: Packages.gz does not match Packages" >&2
    exit 1
}

# 3. Release metadata headers and SHA256 table match Packages and Packages.gz.
grep -qx 'Origin: ucum-rust' "$apt_dir_abs/Release" || {
    echo "error: Release missing 'Origin: ucum-rust'" >&2
    exit 1
}
grep -qx 'Label: ucum-rust' "$apt_dir_abs/Release" || {
    echo "error: Release missing 'Label: ucum-rust'" >&2
    exit 1
}
grep -qx 'Architectures: amd64 arm64' "$apt_dir_abs/Release" || {
    echo "error: Release missing 'Architectures: amd64 arm64'" >&2
    exit 1
}
if grep -qE '^(Suite|Codename):' "$apt_dir_abs/Release"; then
    echo "error: flat repository Release must not contain Suite: or Codename:" >&2
    exit 1
fi

for f in Packages Packages.gz; do
    actual_sha=$(sha256_of "$apt_dir_abs/$f")
    actual_size=$(wc -c < "$apt_dir_abs/$f" | tr -d '[:space:]')
    awk -v file="$f" -v sha="$actual_sha" -v size="$actual_size" '
        /^SHA256:$/ { in_sha = 1; next }
        /^[^ ]/ { in_sha = 0 }
        in_sha && $3 == file {
            found++
            if ($1 != sha || $2 != size) bad = 1
        }
        END {
            if (found != 1 || bad) exit 1
        }
    ' "$apt_dir_abs/Release" || {
        echo "error: Release SHA256 entry mismatch for $f (expected $actual_sha $actual_size)" >&2
        exit 1
    }
done

# 4. InRelease clearsigned message matches Release byte-for-byte with Hash: SHA512.
first_line=""
IFS= read -r first_line < "$apt_dir_abs/InRelease" || true
[ "$first_line" = "-----BEGIN PGP SIGNED MESSAGE-----" ] || {
    echo "error: InRelease does not start with PGP signed message header" >&2
    exit 1
}
awk '
    NR == 1 { next }
    header_done == 0 {
        if ($0 == "") { header_done = 1; next }
        if ($0 == "Hash: SHA512") saw_sha512 = 1
        next
    }
    $0 == "-----BEGIN PGP SIGNATURE-----" { exit }
    {
        if (substr($0, 1, 2) == "- ") print substr($0, 3)
        else print $0
    }
    END {
        if (!saw_sha512) exit 2
    }
' "$apt_dir_abs/InRelease" > "$work/InRelease.body" || {
    echo "error: InRelease must specify Hash: SHA512" >&2
    exit 1
}
cmp -s "$work/InRelease.body" "$apt_dir_abs/Release" || {
    echo "error: InRelease cleartext body does not match Release" >&2
    exit 1
}

# 5. Parse and validate Packages stanzas (must cover amd64 and arm64 for ucum).
awk '
    function flush() {
        if (pkg == "" && ver == "" && arch == "" && file == "" && size == "" && sha == "") return
        if (pkg != "ucum") { print "unexpected package: " pkg > "/dev/stderr"; exit 1 }
        if (ver == "" || ver !~ /^[0-9A-Za-z.+~-]+-[0-9A-Za-z.+~-]+$/) {
            print "invalid version: " ver > "/dev/stderr"; exit 1
        }
        if (arch != "amd64" && arch != "arm64") {
            print "unexpected architecture: " arch > "/dev/stderr"; exit 1
        }
        if (seen[arch]) { print "duplicate architecture: " arch > "/dev/stderr"; exit 1 }
        seen[arch] = 1
        if (file !~ "^ucum_[0-9A-Za-z.+~-]+_" arch "\\.deb$" || index(file, "..") > 0 || index(file, "/") > 0) {
            print "unsafe filename: " file > "/dev/stderr"; exit 1
        }
        if (size !~ /^[1-9][0-9]*$/) {
            print "invalid size for " file ": " size > "/dev/stderr"; exit 1
        }
        if (sha !~ /^[0-9a-f]{64}$/) {
            print "invalid sha256 for " file ": " sha > "/dev/stderr"; exit 1
        }
        if (common_ver == "") common_ver = ver
        else if (ver != common_ver) {
            print "mismatched versions: " common_ver " vs " ver > "/dev/stderr"; exit 1
        }
        print ver "\t" file "\t" size "\t" sha
        pkg = ver = arch = file = size = sha = ""
    }
    /^$/ { flush(); next }
    /^Package: / { pkg = substr($0, 10); next }
    /^Version: / { ver = substr($0, 10); next }
    /^Architecture: / { arch = substr($0, 15); next }
    /^Filename: / { file = substr($0, 11); next }
    /^Size: / { size = substr($0, 7); next }
    /^SHA256: / { sha = substr($0, 9); next }
    END {
        flush()
        if (!seen["amd64"] || !seen["arm64"]) {
            print "Packages must contain both amd64 and arm64 entries for ucum" > "/dev/stderr"
            exit 1
        }
    }
' "$apt_dir_abs/Packages" > "$work/entries.tsv"

# 6. Daemonless OpenPGP key and signature verification.
gpg --homedir "$tmp_gpg" --batch --no-autostart --with-colons --show-keys "$apt_dir_abs/ucum-rust.gpg" \
    > "$work/keys.colons" || {
    echo "error: failed to read OpenPGP public key $apt_dir_abs/ucum-rust.gpg" >&2
    exit 1
}

awk -F: -v expected="$expected_fpr" '
    $1 == "pub" {
        pub_count++
        if (pub_count != 1) { print "expected exactly one public key" > "/dev/stderr"; exit 1 }
        if ($2 == "e" || $2 == "r" || $2 == "i") {
            print "primary public key is not valid (status: " $2 ")" > "/dev/stderr"
            exit 1
        }
        in_primary = 1
        in_sub = 0
        next
    }
    $1 == "sub" {
        in_primary = 0
        sub_valid = ($2 != "e" && $2 != "r" && $2 != "i")
        sub_sign = (index(tolower($12), "s") > 0)
        in_sub = 1
        next
    }
    $1 == "fpr" {
        if (in_primary && primary_fpr == "") {
            primary_fpr = toupper($10)
            if (primary_fpr == expected) matched = 1
        } else if (in_sub && sub_valid && sub_sign && toupper($10) == expected) {
            matched = 1
        }
        next
    }
    END {
        if (pub_count != 1) { print "missing public key record" > "/dev/stderr"; exit 1 }
        if (!matched) {
            print "public key fingerprint mismatch (primary: " primary_fpr ", expected: " expected ")" > "/dev/stderr"
            exit 1
        }
    }
' "$work/keys.colons" || exit 1

verify_sig() {
    label=$1
    shift
    status_out="$work/gpgv.$label.status"
    if ! gpgv --homedir "$tmp_gpg" --status-fd 1 --keyring "$apt_dir_abs/ucum-rust.gpg" "$@" \
        > "$status_out" 2> "$work/gpgv.$label.err"; then
        cat "$work/gpgv.$label.err" >&2
        echo "error: gpgv failed verifying $label" >&2
        exit 1
    fi
    awk -v expected="$expected_fpr" -v label="$label" '
        /^\[GNUPG:\] (EXPKEYSIG|REVKEYSIG|BADSIG|ERRSIG|KEYEXPIRED|KEYREVOKED) / {
            print "error: rejected OpenPGP status for " label ": " $0 > "/dev/stderr"
            bad = 1
        }
        /^\[GNUPG:\] GOODSIG / { goodsig = 1 }
        /^\[GNUPG:\] VALIDSIG / {
            sig_fpr = toupper($3)
            hash_algo = $10
            primary_fpr = toupper($12)
            if (hash_algo != "8" && hash_algo != "9" && hash_algo != "10") {
                print "error: weak or unexpected hash algo for " label ": " hash_algo > "/dev/stderr"
                bad = 1
            }
            if (primary_fpr == expected || sig_fpr == expected) {
                validsig = 1
            } else {
                print "error: VALIDSIG fingerprint mismatch for " label " (sig=" sig_fpr " primary=" primary_fpr " expected=" expected ")" > "/dev/stderr"
                bad = 1
            }
        }
        END {
            if (bad || !goodsig || !validsig) {
                if (!goodsig) print "error: missing GOODSIG for " label > "/dev/stderr"
                if (!validsig) print "error: missing VALIDSIG for " label > "/dev/stderr"
                exit 1
            }
        }
    ' "$status_out" || exit 1
}

verify_sig InRelease "$apt_dir_abs/InRelease"
verify_sig Release.gpg "$apt_dir_abs/Release.gpg" "$apt_dir_abs/Release"

if [ "$verify_only" -eq 1 ]; then
    echo "ok: verified signed apt repository metadata in $apt_dir (key $expected_fpr)"
    exit 0
fi

# 7. Stage and verify each .deb referenced in Packages.
if [ -z "$debs_dir_abs" ]; then
    command -v curl >/dev/null 2>&1 || { echo "error: required command not found: curl" >&2; exit 1; }
fi

while IFS='	' read -r version filename expected_size expected_sha; do
    tag="v${version%-*}"
    dst="$apt_dir_abs/$filename"
    if [ -n "$debs_dir_abs" ]; then
        src="$debs_dir_abs/$filename"
        [ -s "$src" ] || { echo "error: missing or empty deb file: $src" >&2; exit 1; }
        if [ ! "$src" -ef "$dst" ]; then
            cp "$src" "$dst"
        fi
    else
        url="$base_url/$tag/$filename"
        echo "fetching $url"
        curl -fsSL --retry 3 -o "$dst" "$url"
    fi
    actual_size=$(wc -c < "$dst" | tr -d '[:space:]')
    actual_sha=$(sha256_of "$dst")
    [ "$actual_size" = "$expected_size" ] || {
        echo "error: size mismatch for $filename (got $actual_size, expected $expected_size)" >&2
        exit 1
    }
    [ "$actual_sha" = "$expected_sha" ] || {
        echo "error: sha256 mismatch for $filename (got $actual_sha, expected $expected_sha)" >&2
        exit 1
    }
    chmod 644 "$dst"
    echo "ok: $filename ($actual_size bytes, sha256 $actual_sha)"
done < "$work/entries.tsv"
