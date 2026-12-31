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

.PHONY: check smoke test-changed ci-fast test-ci-local install-hooks ci-minimum-supported-rust-version test-coverage test-benchmarks publish publish-homebrew publish-bottles deb apt-repo dist cargo-dist publish-cargo-dist formula winget choco publish-choco scoop publish-scoop github-pages site-table container scan-container verify-container test-container test-container-independence publish-container update-container-pins

# The crate's checks from CI: format, Clippy, tests, script tests, and docs.
# The MSRV (ci-minimum-supported-rust-version), coverage (test-coverage), the
# website, and the Windows jobs are separate.
check:
	bin/test-ci-local
	. bin/ci-rust-env.sh && cargo fmt --all -- --check
	. bin/ci-rust-env.sh && cargo clippy --all-targets --all-features -- -D warnings
	. bin/ci-rust-env.sh && cargo test --all-features
	sh tests/apt/scripts.sh
	sh tests/cargo_dist/scripts.sh
	sh tests/winget/scripts.sh
	sh tests/choco/scripts.sh
	sh tests/scoop/scripts.sh
	sh tests/homebrew/scripts.sh
	. bin/ci-rust-env.sh && cargo test --bench ucum
	. bin/ci-rust-env.sh && RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps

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
	split=$$(git subtree split -q --prefix=$(PAGES_PREFIX)) && test -n "$$split" && \
		git push $(PAGES_REMOTE) "$$split":refs/heads/main

# Build Linux packages with cargo-dist + cargo-deb, sign the multi-version
# APT repository, and push it to git@github.com:ucum-rust/apt.git.
APT_SIGNING_KEY ?= 82BF111F447042D14B08AF68D2724C1A0E3153FD

deb:
	bin/make-deb

apt-repo:
	. bin/ci-rust-env.sh && PATH="$$HOME/.cargo/bin:$$PATH" bin/check-deb --apt-notices
	rm -rf target/apt
	. bin/ci-rust-env.sh && PATH="$$HOME/.cargo/bin:$$PATH" \
		bin/cargo-dist-apt --gpg-key-id "$(APT_SIGNING_KEY)"

# Release archives of the ucum command, as .github/workflows/release.yml builds.
dist:
	bin/make-dist

# Repackage the published archives and verify their original checksums.
cargo-dist:
	bin/make-cargo-dist --release

publish-cargo-dist:
	bin/publish-cargo-dist

# Point the Homebrew formula at a published release's prebuilt binaries, and
# make its bottles, in target/bottles/.
formula:
	rm -rf target/release-sums && mkdir -p target/release-sums
	version=$$(bin/workspace-version) && gh release download "v$$version" --repo ucum-rust/ucum-rust \
		--pattern "ucum-$$version-*.tar.gz" --pattern "ucum-$$version-*.tar.gz.sha256" --dir target/release-sums
	rm -rf target/bottles && bin/make-bottles target/release-sums target/bottles
	bin/make-formula target/release-sums target/bottles > target/bottles/ucum.rb && \
		mv target/bottles/ucum.rb $(TAP_PREFIX)/Formula/ucum.rb

# Attach the bottles that `make formula` made to a release of the tap. Do this
# before pushing the formula, which names them.
publish-bottles:
	bin/publish-bottles

# Write the winget manifest of a published release, in target/winget/, to submit
# to microsoft/winget-pkgs.
winget:
	bin/make-winget --release

# Write the Chocolatey package files of a published release, in target/choco/.
choco:
	bin/make-choco --release

# Pack and push the Chocolatey package to the Chocolatey Community Repository.
publish-choco:
	bin/publish-choco

# Point the Scoop bucket manifest at a published release's prebuilt Windows archives.
SCOOP_REPO := git@github.com:ucum-rust/scoop-bucket.git
SCOOP_PREFIX := scoop-bucket

scoop:
	bin/make-scoop --release --out $(SCOOP_PREFIX)/bucket/ucum.json

# Publish the Scoop bucket, a git subtree like the website and Homebrew tap.
# Commit first, and release the ucum-cli version the manifest names before
# publishing it.
publish-scoop:
	@git diff --quiet HEAD -- $(SCOOP_PREFIX) \
		|| { echo "error: uncommitted changes in $(SCOOP_PREFIX); commit them first"; exit 1; }
	@! grep -q '"0\{64\}"' $(SCOOP_PREFIX)/bucket/ucum.json \
		|| { echo "error: the Scoop manifest has no checksums; run 'make scoop' after the release"; exit 1; }
	@version=$$(bin/workspace-version) && grep -Fq "\"version\": \"$$version\"" $(SCOOP_PREFIX)/bucket/ucum.json \
		|| { echo "error: $(SCOOP_PREFIX)/bucket/ucum.json does not match Cargo.toml version"; exit 1; }
	split=$$(git subtree split -q --prefix=$(SCOOP_PREFIX)) && test -n "$$split" && \
		git push $(SCOOP_REPO) "$$split":refs/heads/main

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
	split=$$(git subtree split -q --prefix=$(TAP_PREFIX)) && test -n "$$split" && \
		git push $(TAP_REPO) "$$split":refs/heads/main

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
