# The gate. `make check` is what CI runs; a change is done when it passes.

.PHONY: check check-rust check-deps check-android check-privacy fix hooks

check: check-privacy check-rust check-deps check-android

# Formatting, lints (warnings are errors), docs and tests of the desktop agent.
check-rust: export RUSTDOCFLAGS = -D warnings
check-rust:
	cargo fmt --all --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo doc --no-deps --document-private-items --locked
	cargo test --locked

# Vulnerabilities, licences and sources of the desktop agent's dependencies.
check-deps:
	@command -v cargo-deny >/dev/null || { echo "cargo-deny is missing: cargo install --locked cargo-deny"; exit 1; }
	cargo deny check

# Formatting, code smells, Android lint (warnings are errors), tests and the build of the app.
check-android:
	cd android && ./gradlew :app:ktlintCheck :app:detekt :app:lintDebug :app:testDebugUnitTest :app:assembleDebug

# Nothing personal in a public repository: only example tailnet addresses and names.
check-privacy:
	sh scripts/check-privacy.sh

# Applies the formatting that the checks demand.
fix:
	cargo fmt --all
	cd android && ./gradlew :app:ktlintFormat

# Runs the gate before every commit. Once per clone.
hooks:
	git config core.hooksPath .githooks
