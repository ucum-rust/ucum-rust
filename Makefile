# Publishing the website.
#
# ucum-rust.github.io/ is a git subtree. `git subtree split` replays that
# directory's history as a standalone commit whose root is the site itself,
# which is the shape the pages repo needs; pushing it there fires that
# repo's deploy workflow. Requires a `pages` remote:
#
#   git remote add pages git@github.com:ucum-rust/ucum-rust.github.io.git

PAGES_REMOTE := pages
PAGES_PREFIX := ucum-rust.github.io

.PHONY: check smoke test-changed ci-fast test-ci-local install-hooks ci-minimum-supported-rust-version test-coverage test-benchmarks publish publish-homebrew publish-bottles deb apt-repo dist cargo-dist publish-cargo-dist formula winget github-pages site-table container scan-container verify-container test-container test-container-independence publish-container update-container-pins

# Everything CI runs for the crate.
check:
	cargo fmt --all -- --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test --all-features
	cargo test --bench ucum
	RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps

# Cheap-first local smoke checks (docs/links, ci-local tests, fmt, clippy, unit tests).
smoke:
	bin/ci-local --smoke

# Run local checks only for changed areas.
test-changed:
	bin/ci-local --changed

# Smoke plus integration tests, doctests, benchmark check, and rustdoc.
ci-fast:
	bin/ci-local --fast

# Self-tests for bin/ci-changes, bin/ci-local, and .githooks/pre-push.
test-ci-local:
	bin/test-ci-local

# Configure this clone to use the versioned .githooks/ directory.
install-hooks:
	bin/install-hooks

# Check and test on Rust N-2 (the MSRV) and N-1.
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

# Coverage report via cargo-llvm-cov.
test-coverage:
	bin/test-coverage

# Criterion benchmarks.
test-benchmarks:
	bin/test-benchmarks

# Regenerate the website's unit table from the crate (spec/09 rule 3).
site-table:
	cd $(PAGES_PREFIX) && pnpm run gen:units

publish:
	@git diff --quiet HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	git fetch $(PAGES_REMOTE)
	git push $(PAGES_REMOTE) \
		"$$(git subtree split -q --prefix=$(PAGES_PREFIX))":refs/heads/main \
		--force-with-lease

# Debian packages of the ucum command (amd64 and arm64), and a signed apt
# repository of the published release's packages in ucum-rust.github.io/static/apt/.
APT_SIGNING_KEY ?= 82BF111F447042D14B08AF68D2724C1A0E3153FD

deb:
	bin/make-deb

apt-repo:
	rm -rf target/release-debs && mkdir -p target/release-debs
	tag="v$$(bin/workspace-version)" && gh release download "$$tag" \
		--repo ucum-rust/ucum-rust \
		--pattern '*.deb' --dir target/release-debs
	APT_SIGNING_KEY="$(APT_SIGNING_KEY)" bin/make-apt-repo target/release-debs $(PAGES_PREFIX)/static/apt

# Release archives of the ucum command, as .github/workflows/release.yml builds.
dist:
	bin/make-dist

# Build cargo-dist installers, manifest, and archives in target/cargo-dist/
# from a published release's archives (or from target/dist/ after `make dist`).
cargo-dist:
	rm -rf target/release-archives && mkdir -p target/release-archives
	tag="v$$(bin/workspace-version)" && gh release download "$$tag" \
		--repo ucum-rust/ucum-rust \
		--pattern 'ucum-[0-9]*.tar.gz' --pattern 'ucum-[0-9]*.zip' \
		--dir target/release-archives
	bin/make-cargo-dist target/release-archives target/cargo-dist

publish-cargo-dist:
	bin/publish-cargo-dist

# Point the Homebrew formula at a published release's prebuilt binaries, and
# make its bottles, in target/bottles/.
formula:
	rm -rf target/release-sums && mkdir -p target/release-sums
	tag="v$$(bin/workspace-version)" && gh release download "$$tag" \
		--pattern '*.tar.gz' --pattern '*.tar.gz.sha256' --dir target/release-sums
	rm -rf target/bottles && bin/make-bottles target/release-sums target/bottles
	bin/make-formula target/release-sums target/bottles > $(TAP_PREFIX)/Formula/ucum.rb

# Attach the bottles that `make formula` made to a release of the tap. Do this
# before pushing the formula, which names them.
publish-bottles:
	bin/publish-bottles

# Write the winget manifest of a published release, in target/winget/, to submit
# to microsoft/winget-pkgs.
winget:
	rm -rf target/release-sums && mkdir -p target/release-sums
	tag="v$$(bin/workspace-version)" && \
		gh release download "$$tag" --pattern '*-windows-msvc.zip.sha256' --dir target/release-sums && \
		RELEASE_DATE="$$(gh release view "$$tag" --json publishedAt --jq '.publishedAt[:10]')" \
		bin/make-winget target/release-sums

# Publish the Homebrew tap, a git subtree like the website. Commit first, and
# release the ucum-cli version the formula names before publishing it.
TAP_REPO := git@github.com:ucum-rust/homebrew-tap.git
TAP_PREFIX := homebrew-tap

publish-homebrew:
	@git diff --quiet HEAD -- $(TAP_PREFIX) \
		|| { echo "error: uncommitted changes in $(TAP_PREFIX); commit them first"; exit 1; }
	@! grep -q '"0\{64\}"' $(TAP_PREFIX)/Formula/ucum.rb \
		|| { echo "error: the formula has no checksums; run 'make formula' after the release"; exit 1; }
	bin/publish-bottles --check
	git push $(TAP_REPO) \
		"$$(git subtree split -q --prefix=$(TAP_PREFIX))":refs/heads/main

# The plain `git subtree push` porcelain (spec/monorepo-github-pages/index.md);
# see bin/make-github-pages. Prefer `publish`.
github-pages:
	bin/make-github-pages

# OCI container builds, scanning, verification, and independence tests with
# rootless Podman (spec/containerization-with-podman/index.md).
container:
	bin/make-container

scan-container:
	bin/scan-container

verify-container:
	bin/verify-container target/container/ucum-*.oci.tar

test-container:
	bin/test-container

test-container-independence:
	bin/test-container --independence

publish-container:
	bin/publish-container --registry "$$CONTAINER_REGISTRY"

update-container-pins:
	bin/update-container-pins
