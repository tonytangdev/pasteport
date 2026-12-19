# The gate. `make check` is what CI runs; a change is done when it passes.

# Named one by one, because ios/ also holds what Xcode generates.
SWIFT_SOURCES = App Controls Intents Share Shared PhonePasteKit/Package.swift PhonePasteKit/Sources PhonePasteKit/Tests

.PHONY: check check-rules check-rust check-deps check-android check-ios mac-app fix hooks

check: check-rules check-rust check-deps check-android check-ios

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

# Formatting, tests and the build of the iOS app (warnings are errors). Only a
# Mac can do it; elsewhere CI has the last word.
check-ios:
ifeq ($(shell uname),Darwin)
	cd ios && xcrun swift-format lint --strict --recursive $(SWIFT_SOURCES)
	cd ios/PhonePasteKit && swift test -Xswiftc -warnings-as-errors
	cd ios && xcodebuild -quiet -project PhonePaste.xcodeproj -scheme PhonePaste -destination 'generic/platform=iOS Simulator' -derivedDataPath build CODE_SIGNING_ALLOWED=NO build
else
	@echo "check-ios skipped: it needs a Mac with Xcode"
endif

# The desktop agent as an app that can live in /Applications. With VERSION=1.2.3,
# the one a release is made from, for Apple silicon and Intel.
mac-app:
	sh scripts/build-mac-app.sh $(VERSION)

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
ifeq ($(shell uname),Darwin)
	cd ios && xcrun swift-format format --in-place --recursive $(SWIFT_SOURCES)
endif

# Runs the gate before every commit. Once per clone.
hooks:
	git config core.hooksPath .githooks
