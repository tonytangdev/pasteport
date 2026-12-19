#!/bin/sh
# No file longer than 300 lines: a longer one is doing more than one job, so
# split it by responsibility. Files that tools generate are not ours to split.
set -eu

limit=300
generated='^(Cargo\.lock|LICENSE|android/gradlew|android/gradlew\.bat|android/gradle/wrapper/.*|ios/PhonePaste\.xcodeproj/project\.pbxproj|.*\.png|.*\.wav)$'

too_long=$(git ls-files | grep -vE "$generated" | while read -r file; do
    [ -f "$file" ] || continue
    lines=$(wc -l < "$file" | tr -d ' ')
    [ "$lines" -le "$limit" ] || echo "$file: $lines lines"
done)
if [ -n "$too_long" ]; then
    echo "size: longer than $limit lines; split by responsibility" >&2
    echo "$too_long" | sed 's/^/    /' >&2
    exit 1
fi
