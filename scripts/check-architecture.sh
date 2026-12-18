#!/bin/sh
# Enforces the hexagonal rule and the test seams from AGENTS.md.
#
#   core      decides, and reaches the world only through a port
#   adapter   touches the operating system, a framework or a UI toolkit
#
# Desktop agent: src/main.rs and files in src/adapters/ are adapters; every
# other file in src/ is core.
# Android app: files named *Activity.kt, *Service.kt, *Receiver.kt and
# Settings.kt are adapters; every other main source file is core.
# A new file is therefore core unless its name says otherwise.
set -eu

failed=0
fail() {
    echo "architecture: $1" >&2
    echo "$2" | sed 's/^/    /' >&2
    failed=1
}

# --- Desktop agent -----------------------------------------------------------

# The crates the core may use. axum and ureq speak HTTP, which a strict
# reading would also put in adapters: that is the known gap AGENTS.md mentions.
# Growing this list is an architecture decision for the owner, not a fix.
core_crates='axum|url|ureq'

rust_core=$(git ls-files 'src/*.rs' | grep -vE '^src/(main\.rs$|adapters/)')

# Every other dependency belongs to adapters.
adapter_crates=$(
    awk '/^\[/ { on = ($0 ~ /dependencies\]$/ && $0 !~ /dev-dependencies/) } on && /^[a-z0-9_-]+ *=/ { print $1 }' Cargo.toml |
        tr '-' '_' | grep -vxE "$core_crates" | paste -sd '|' -
)
found=$(grep -nE "(^|[^A-Za-z0-9_])($adapter_crates)::" $rust_core | grep -vE '^[^:]+:[0-9]+: *//' || true)
[ -z "$found" ] || fail "the core uses a crate that belongs in an adapter; reach it through a port" "$found"

found=$(grep -nE '(^|[^A-Za-z0-9_])std::(process|env|fs)([^A-Za-z0-9_]|$)' $rust_core | grep -vE '^[^:]+:[0-9]+: *//' || true)
[ -z "$found" ] || fail "the core touches the operating system; that is an adapter's job" "$found"

found=$(grep -nE '(^|[^A-Za-z0-9_])adapters([^A-Za-z0-9_]|$)' $rust_core | grep -vE '^[^:]+:[0-9]+: *//' || true)
[ -z "$found" ] || fail "the core names an adapter; dependencies point inwards" "$found"

# Tests go through the seams in tests/, never around them.
found=$(grep -nE '#\[(cfg\(test\)|test|tokio::test)' $(git ls-files 'src/*.rs') || true)
[ -z "$found" ] || fail "a test inside src/ goes around the seams; put it in tests/, through the HTTP API or a port" "$found"

# --- Android app -------------------------------------------------------------

adapter_file='/([A-Za-z]+(Activity|Service|Receiver)|Settings)\.kt$'
kotlin_main=$(git ls-files 'android/app/src/main/*.kt')
kotlin_core=$(echo "$kotlin_main" | grep -vE "$adapter_file")
adapter_names=$(echo "$kotlin_main" | grep -E "$adapter_file" | sed -E 's|.*/([A-Za-z]+)\.kt$|\1|' | paste -sd '|' -)

found=$(grep -nE '^import (android|androidx)\.' $kotlin_core || true)
[ -z "$found" ] || fail "the core imports Android; reach it through a port, or name the file as an adapter" "$found"

# An adapter is driven by Android and drives the core, never the other way round.
found=$(grep -nE "(^|[^A-Za-z0-9_])($adapter_names)([^A-Za-z0-9_]|\$)" $kotlin_core | grep -vE '^[^:]+:[0-9]+: *(//|\*|/\*)' || true)
[ -z "$found" ] || fail "the core names an adapter; dependencies point inwards" "$found"

# Tests are plain JVM tests of the core, with stand-ins on real sockets.
found=$(grep -nE '^import (android|androidx|io\.mockk|org\.mockito|org\.robolectric)\.' $(git ls-files 'android/app/src/test/*.kt') || true)
[ -z "$found" ] || fail "a test reaches for Android or a mocking library; test the core through its seams with a stand-in" "$found"

exit $failed
