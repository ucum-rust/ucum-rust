# shellcheck shell=sh
# Shared by the packaging scripts. Keep hash failures visible even in shells
# without pipefail, and read bare digest files as a single record.
release_sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        digest_line=$(sha256sum < "$1") || return 1
    else
        digest_line=$(shasum -a 256 < "$1") || return 1
    fi
    printf '%s\n' "${digest_line%% *}"
}

read_release_sha256() {
    LC_ALL=C awk '
        { sub(/\r$/, ""); digest = $0 }
        END {
            if (NR != 1 || length(digest) != 64 || digest ~ /[^0-9a-fA-F]/) exit 1
            print tolower(digest)
        }
    ' "$1" || { echo "error: bad SHA-256 in $1" >&2; return 1; }
}
