# The gate. `make check` is what CI runs; a change is done when it passes.

.PHONY: check check-rules check-rust check-deps check-android fix hooks

check: check-rules check-rust check-deps check-android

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

# The rules of AGENTS.md that the language linters cannot see:
# - privacy: only example tailnet addresses and names in a public repository
# - architecture: the hexagonal rule and the test seams
# - suppressions: no check switched off without a written reason
# - size: no file longer than 300 lines
# - comments: none that only repeats the code under it
# - tests: behavioural and maintainable, as far as a script can tell
check-rules:
	sh scripts/check-privacy.sh
	sh scripts/check-architecture.sh
	sh scripts/check-suppressions.sh
	sh scripts/check-size.sh
	python3 scripts/check-comments.py
	sh scripts/check-tests.sh

# Applies the formatting that the checks demand.
fix:
	cargo fmt --all
	cd android && ./gradlew :app:ktlintFormat

# Runs the gate before every commit. Once per clone.
hooks:
	git config core.hooksPath .githooks
