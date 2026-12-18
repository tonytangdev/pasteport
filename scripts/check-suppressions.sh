#!/bin/sh
# Enforces "never weaken a lint without a written reason" where the linters
# themselves do not. (Rust is covered by clippy: a bare `allow`, or one
# without `reason = "..."`, is already an error.)
set -eu

failed=0
fail() {
    echo "suppressions: $1" >&2
    echo "$2" | sed 's/^/    /' >&2
    failed=1
}

# Prints "file:line: text" for each line matching $1 whose previous line does
# not match $2.
without_reason_above() {
    pattern=$1 reason=$2
    shift 2
    awk -v pattern="$pattern" -v reason="$reason" '
        FNR == 1 { previous = "" }
        $0 ~ pattern && previous !~ reason { print FILENAME ":" FNR ": " $0 }
        { previous = $0 }
    ' "$@"
}

kotlin=$(git ls-files 'android/*.kt' 'android/*.kts')
xml=$(git ls-files 'android/app/src/*.xml')

# Kotlin: a suppression sits under a comment saying why (or under another
# suppression that does).
found=$(without_reason_above '@Suppress(Lint)?[(]' '^ *(//|@Suppress)' $kotlin)
[ -z "$found" ] || fail "a Kotlin suppression needs a comment on the line above saying why" "$found"

# Kotlin and XML: these switch checks off with no room for a reason.
found=$(grep -nE 'ktlint-disable|noinspection|detekt:disable|tools:ignore|@file:Suppress' $kotlin $xml || true)
[ -z "$found" ] || fail "use @Suppress on the narrowest declaration, under a comment saying why" "$found"

# detekt: a rule is switched off only under a comment starting with "# Off:".
found=$(awk '
    /^ *#/ { block = (previous ~ /^ *#/ ? block : "") $0 }
    /^ *[A-Za-z-]+: *$/ { rule = $0; has_reason = (previous ~ /^ *#/ && block ~ /# Off:/) }
    /active: *false/ && !has_reason { print FILENAME ":" FNR ": " rule }
    { previous = $0 }
' android/app/detekt.yml)
[ -z "$found" ] || fail "a detekt rule is switched off only under a comment starting with '# Off:' that says why" "$found"

# Android lint: each ignored check sits under its own comment.
found=$(without_reason_above '<issue ' '-->' android/app/lint.xml)
[ -z "$found" ] || fail "each ignored Android lint check needs its own comment on the line above saying why" "$found"

# Gradle: checks are not switched off from the build script.
found=$(grep -nE '(disable|ignoreWarnings|abortOnError *= *false|warningsAsErrors *= *false|allWarningsAsErrors *= *false|baseline)' $(git ls-files 'android/*.kts') | grep -vE '^[^:]+:[0-9]+: *//' || true)
[ -z "$found" ] || fail "lint settings are loosened in android/app/lint.xml with a reason, not in the build script" "$found"

# The app keeps no log: what is sent is often a password.
found=$(grep -nE '(^import android\.util\.Log|println\(|System\.(out|err)|printStackTrace)' $(git ls-files 'android/app/src/main/*.kt') || true)
[ -z "$found" ] || fail "the Android app keeps no log; show the person a message instead" "$found"

# Swift: the same, for what turns the compiler's or the formatter's checks off.
swift=$(git ls-files 'ios/*.swift')
found=$(without_reason_above '(// swift-format-ignore|@unchecked |nonisolated[(]unsafe[)]|@preconcurrency )' '^ *//' $swift)
[ -z "$found" ] || fail "a Swift suppression needs a comment on the line above saying why" "$found"

found=$(grep -nE '(^|[^A-Za-z0-9_])(print|debugPrint|NSLog|os_log|Logger)\(' $swift || true)
[ -z "$found" ] || fail "the iOS app keeps no log; show the person a message instead" "$found"

exit $failed
