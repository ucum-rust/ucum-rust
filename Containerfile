# Multi-stage OCI Containerfile for the static musl `ucum` CLI binary.
# Build and run with rootless Podman. No Docker or Google images, syntax
# frontends, or hosted services are used (spec/containerization-with-podman).

# Default to host-provided BUILDPLATFORM when available.
ARG BUILDPLATFORM

# Optional offline input cache context (--build-context cache=target/container-cache).
# Uses COPY --from=cache instead of bind mounts so SELinux-enforcing hosts
# (including Fedora Podman Machine) read cached artifacts cleanly.
FROM scratch AS cache
WORKDIR /

# Builder base: Fedora 45 (multi-arch OCI index, linux/amd64 and linux/arm64).
FROM --platform=$BUILDPLATFORM registry.fedoraproject.org/fedora:45@sha256:e8f557c53f9cf21c1d1ee7a48630a1ab719ce43e3d3685b3c09ece33954eae8e AS builder

ARG BUILDPLATFORM
ARG BUILDARCH
ARG TARGETARCH

# Pinned Rust 1.100.1 toolchain (must match rust-toolchain.toml and container/pins.env).
ENV RUST_VERSION=1.100.1 \
    RUST_DIST_URL=https://static.rust-lang.org/dist \
    RUSTC_AARCH64_GNU_SHA256=1c195c642704e29d908f784e4df6b3fd90bc792f8ac8a1b222b1dfa36c8f9e40 \
    RUSTC_X86_64_GNU_SHA256=e8e8f0a79da23a7526aea34f2da59e96ea8f51e4ef5e5a3831f71f41e63a495e \
    CARGO_AARCH64_GNU_SHA256=c1996df187de68a3b637a211424ad17988c78eed483199067333081f38989ee9 \
    CARGO_X86_64_GNU_SHA256=f0a81f7ea2e3238e85fadb3b9f5bc03111ed368697a04dd350567f6ed836d638 \
    RUST_STD_AARCH64_GNU_SHA256=0d3133492cb063e54073458f05dc59d7ec05a944f6942f47854b6aef74b6ec26 \
    RUST_STD_X86_64_GNU_SHA256=27c6ff8ce7d6a968dc98c74e0c214a92a1e7b61d7c2b027189040bc649a4bdc1 \
    RUST_STD_AARCH64_MUSL_SHA256=af15016b12ee0e63c54c6142c4dd141a6cdbd98cba2ccecbc1e1ab22eadc7353 \
    RUST_STD_X86_64_MUSL_SHA256=077a34ee391534782ff4b33e7d47f9517f694b92ae7c60e2a8526cce043da8ad

COPY --from=cache / /cache/

# Install gcc and binutils (host proc-macro linking and readelf linkage check)
# from cached RPMs when available, otherwise from Fedora's signed repositories.
RUN set -eu; \
    if [ -d /cache/rpms ] && ls /cache/rpms/*.rpm >/dev/null 2>&1; then \
        rpm -Uvh --replacepkgs /cache/rpms/*.rpm; \
    else \
        dnf -y --setopt=install_weak_deps=False install gcc binutils; \
        dnf clean all; \
    fi

# Install pinned Rust components (host gnu toolchain + target musl std) with
# mandatory SHA-256 verification before unpacking.
RUN set -eu; \
    build_arch="${BUILDARCH:-}"; \
    if [ -z "$build_arch" ]; then \
        case "$(uname -m)" in \
            aarch64|arm64) build_arch=arm64 ;; \
            x86_64|amd64)  build_arch=amd64 ;; \
            *) echo "error: unsupported host architecture: $(uname -m)" >&2; exit 1 ;; \
        esac; \
    fi; \
    target_arch="${TARGETARCH:-$build_arch}"; \
    case "$build_arch" in \
        arm64|aarch64) \
            host_triple=aarch64-unknown-linux-gnu; \
            rustc_sha="$RUSTC_AARCH64_GNU_SHA256"; \
            cargo_sha="$CARGO_AARCH64_GNU_SHA256"; \
            host_std_sha="$RUST_STD_AARCH64_GNU_SHA256" ;; \
        amd64|x86_64) \
            host_triple=x86_64-unknown-linux-gnu; \
            rustc_sha="$RUSTC_X86_64_GNU_SHA256"; \
            cargo_sha="$CARGO_X86_64_GNU_SHA256"; \
            host_std_sha="$RUST_STD_X86_64_GNU_SHA256" ;; \
        *) echo "error: unsupported BUILDARCH: $build_arch" >&2; exit 1 ;; \
    esac; \
    case "$target_arch" in \
        arm64|aarch64) \
            target_triple=aarch64-unknown-linux-musl; \
            target_std_sha="$RUST_STD_AARCH64_MUSL_SHA256" ;; \
        amd64|x86_64) \
            target_triple=x86_64-unknown-linux-musl; \
            target_std_sha="$RUST_STD_X86_64_MUSL_SHA256" ;; \
        *) echo "error: unsupported TARGETARCH: $target_arch" >&2; exit 1 ;; \
    esac; \
    mkdir -p /tmp/rust; \
    cd /tmp/rust; \
    install_component() { \
        file="$1"; \
        sha="$2"; \
        if [ -f "/cache/rust/$file" ]; then \
            cp "/cache/rust/$file" "$file"; \
        else \
            curl -fsSLO "$RUST_DIST_URL/$file"; \
        fi; \
        printf '%s  %s\n' "$sha" "$file" | sha256sum -c -; \
        tar -xf "$file"; \
        "./${file%.tar.xz}/install.sh" --prefix=/usr/local --disable-ldconfig; \
        rm -rf "$file" "${file%.tar.xz}"; \
    }; \
    install_component "rustc-${RUST_VERSION}-${host_triple}.tar.xz" "$rustc_sha"; \
    install_component "cargo-${RUST_VERSION}-${host_triple}.tar.xz" "$cargo_sha"; \
    install_component "rust-std-${RUST_VERSION}-${host_triple}.tar.xz" "$host_std_sha"; \
    install_component "rust-std-${RUST_VERSION}-${target_triple}.tar.xz" "$target_std_sha"; \
    rm -rf /tmp/rust; \
    printf '%s\n' "$build_arch" > /tmp/build_arch; \
    printf '%s\n' "$target_arch" > /tmp/target_arch; \
    printf '%s\n' "$target_triple" > /tmp/target_triple

WORKDIR /work

COPY Cargo.toml Cargo.lock LICENSE-APACHE LICENSE-MIT LICENSE.md README.md ./
COPY LICENSES ./LICENSES
COPY src ./src
COPY ucum-core ./ucum-core
COPY ucum-fake ./ucum-fake
COPY ucum-cli ./ucum-cli
COPY bin/make-third-party-notices bin/make-container-sbom bin/workspace-version ./bin/

# Build static musl binary, verify ELF architecture and static linkage,
# generate third-party notices and CycloneDX SBOM, and stage /out.
RUN set -eu; \
    build_arch="$(cat /tmp/build_arch)"; \
    target_arch="$(cat /tmp/target_arch)"; \
    target_triple="$(cat /tmp/target_triple)"; \
    if [ -d /cache/vendor ] && [ -n "$(ls -A /cache/vendor 2>/dev/null || true)" ]; then \
        mkdir -p .cargo; \
        printf '%s\n' \
            '[source.crates-io]' \
            'replace-with = "vendored-sources"' \
            '' \
            '[source.vendored-sources]' \
            'directory = "/cache/vendor"' \
            > .cargo/config.toml; \
        export CARGO_NET_OFFLINE=true; \
        export CARGO_VENDOR_DIR=/cache/vendor; \
    fi; \
    linker_var="CARGO_TARGET_$(printf '%s' "$target_triple" | tr 'a-z-' 'A-Z_')_LINKER"; \
    env "$linker_var=rust-lld" CARGO_PROFILE_RELEASE_STRIP=true \
        cargo build --release --locked -p ucum-cli --target "$target_triple"; \
    bin="target/${target_triple}/release/ucum"; \
    case "$target_arch" in \
        arm64|aarch64) expected_machine="AArch64" ;; \
        amd64|x86_64)  expected_machine="Advanced Micro Devices X86-64" ;; \
    esac; \
    readelf -h "$bin" | grep -q "Machine:.*${expected_machine}"; \
    if readelf -l "$bin" | grep -q 'INTERP'; then \
        echo "error: binary has a dynamic interpreter (INTERP)" >&2; \
        readelf -l "$bin" >&2; \
        exit 1; \
    fi; \
    if readelf -d "$bin" | grep -q 'NEEDED'; then \
        echo "error: binary has dynamic library dependencies (NEEDED)" >&2; \
        readelf -d "$bin" >&2; \
        exit 1; \
    fi; \
    if [ "$build_arch" = "$target_arch" ]; then \
        ldd_out="$(ldd "$bin" 2>&1 || true)"; \
        case "$ldd_out" in \
            *"not a dynamic executable"*|*"statically linked"*) ;; \
            *) echo "error: unexpected ldd output: $ldd_out" >&2; exit 1 ;; \
        esac; \
        test "$("$bin" convert 1 '[in_i]' cm)" = "2.54"; \
    fi; \
    mkdir -p /out/etc /out/usr/bin /out/usr/share/doc/ucum; \
    printf 'ucum:x:65532:65532:ucum:/nonexistent:/sbin/nologin\n' > /out/etc/passwd; \
    printf 'ucum:x:65532:\n' > /out/etc/group; \
    cp "$bin" /out/usr/bin/ucum; \
    chmod 0755 /out/usr/bin/ucum; \
    cp -R LICENSES LICENSE-APACHE LICENSE-MIT /out/usr/share/doc/ucum/; \
    { \
        cat LICENSE.md; \
        printf '\n---\n\nThe embedded UCUM table is under its own license:\n\n'; \
        cat ucum-core/data/UCUM-LICENSE.md; \
    } > /out/usr/share/doc/ucum/copyright; \
    cp ucum-core/data/UCUM-LICENSE.md /out/usr/share/doc/ucum/UCUM-LICENSE.md; \
    chmod +x bin/make-third-party-notices bin/make-container-sbom bin/workspace-version; \
    bin/make-third-party-notices "$target_triple" > /out/usr/share/doc/ucum/THIRD-PARTY-NOTICES.md; \
    RUST_VERSION="$RUST_VERSION" bin/make-container-sbom "$target_triple" > /out/usr/share/doc/ucum/sbom.cdx.json

# Runtime stage: static executable only; no shell, package manager, or compiler.
# ucum performs no network or timezone operations, so CA certificates and tzdata
# are intentionally omitted.
FROM scratch

LABEL org.opencontainers.image.title="ucum" \
      org.opencontainers.image.description="Unified Code for Units of Measure (UCUM) command-line tool (static musl build)" \
      org.opencontainers.image.url="https://ucum-rust.github.io" \
      org.opencontainers.image.source="https://github.com/ucum-rust/ucum-rust" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only"

COPY --from=builder /out/ /

USER 65532:65532

ENTRYPOINT ["/usr/bin/ucum"]
