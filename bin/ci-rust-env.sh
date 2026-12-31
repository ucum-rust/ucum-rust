#!/bin/sh
# Sourced by ci-local and test-coverage to disable compiler caches and their runners.
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER 2>/dev/null || true
export CARGO_BUILD_RUSTC_WRAPPER=""
export CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER=""
# Use the toolchain rust-toolchain.toml pins, even when another rustc (from
# Homebrew, or a cache shim) comes first on PATH.
if [ -f rust-toolchain.toml ] && command -v rustup >/dev/null 2>&1; then
    if _rustc=$(rustup which rustc 2>/dev/null); then
        PATH="$(dirname "$_rustc"):$PATH"
        export PATH
    fi
fi
if sys_rustdoc=$(command -v rustdoc 2>/dev/null); then
    export CARGO_BUILD_RUSTDOC="$sys_rustdoc"
    export RUSTDOC="$sys_rustdoc"
fi
for _var in $(env | sed -n 's/^\(CARGO_TARGET_[A-Z0-9_]*_RUNNER\)=.*/\1/p'); do
    eval "_val=\${$_var:-}"
    case "$_val" in
        *kache*) unset "$_var" 2>/dev/null || true ;;
    esac
done
export HOST_CC="${HOST_CC_CLEAN:-cc}"
export HOST_CXX="${HOST_CXX_CLEAN:-c++}"
export CC_KNOWN_WRAPPER_CUSTOM=""
