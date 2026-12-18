#!/bin/sh
# Keeps tests behavioural and maintainable, as far as a script can tell.
# Where they sit (the seams, no mocking library) is check-architecture's job.
set -eu

failed=0
fail() {
    echo "tests: $1" >&2
    echo "$2" | sed 's/^/    /' >&2
    failed=1
}

rust_tests=$(git ls-files 'tests/*.rs')
kotlin_tests=$(git ls-files 'android/app/src/test/*.kt')
swift_tests=$(git ls-files 'ios/PhonePasteKit/Tests/*.swift')

found=$(grep -nE '#\[ignore|@Ignore|@Disabled|\.disabled\(' $rust_tests $kotlin_tests $swift_tests || true)
[ -z "$found" ] || fail "a switched-off test checks nothing; fix it or delete it" "$found"

found=$(grep -nE '(thread::sleep|time::sleep|Thread\.sleep|Task\.sleep|delay)\(' $rust_tests $kotlin_tests $swift_tests || true)
[ -z "$found" ] || fail "a test that sleeps is slow and flaky; wait on the thing itself (a reply, a join)" "$found"

# A name says what a person or a device observes, as a sentence.
found=$(awk '
    /#\[(tokio::)?test/ { is_test = 1; next }
    is_test && /fn / {
        name = $0; sub(/.*fn /, "", name); sub(/\(.*/, "", name)
        if (name ~ /^test_/ || split(name, parts, "_") < 4) print FILENAME ":" FNR ": " name
        is_test = 0
    }
' $rust_tests)
[ -z "$found" ] || fail "name the test as a sentence about what is observed, e.g. a_link_is_opened_and_not_copied" "$found"

found=$(awk '
    /@Test/ { is_test = 1; next }
    is_test && /fun / { if ($0 !~ /fun `[^`]+ [^`]+ [^`]+ [^`]+`/) print FILENAME ":" FNR ": " $0; is_test = 0 }
' $kotlin_tests)
[ -z "$found" ] || fail "name the test as a sentence in backticks about what is observed" "$found"

found=$(awk '
    /@Test/ { is_test = 1 }
    is_test && /func / { if ($0 !~ /func `[^`]+ [^`]+ [^`]+ [^`]+`/) print FILENAME ":" FNR ": " $0; is_test = 0 }
' $swift_tests)
[ -z "$found" ] || fail "name the test as a sentence in backticks about what is observed" "$found"

# A test that asserts nothing passes whatever the code does.
found=$(awk '
    function close_test() { if (name != "" && !asserted) print file ":" start ": " name; name = "" }
    FNR == 1 { close_test() }
    /#\[(tokio::)?test|@Test/ { close_test(); pending = 1; if ($0 !~ /func /) next }
    pending && /(fn|fun|func) / { name = $0; sub(/^ */, "", name); file = FILENAME; start = FNR; asserted = 0; pending = 0 }
    name != "" && /assert|#expect/ { asserted = 1 }
    END { close_test() }
' $rust_tests $kotlin_tests $swift_tests)
[ -z "$found" ] || fail "this test asserts nothing, so it cannot fail" "$found"

exit $failed
