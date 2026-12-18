#!/usr/bin/env python3
"""Fails on a comment that only repeats the code under it.

A comment earns its place by saying why. This catches the plainest case of one
that does not: a one-line comment whose every word is already in the name on
the next line, such as "Starts the listener" above `fun startListener()`.
It is a floor, not a judge: AGENTS.md has the rule in full.
"""
import re
import subprocess
import sys

FILLER = set(
    "a an the this that these those it its is are was be of to for in on at by "
    "as and or with from into each every all any new given current our we "
    "returns return gets get sets set does do function method class value".split()
)
COMMENT = re.compile(r"^\s*(?:///?!?|/\*\*?|\*|#)\s?(.*?)\s*(?:\*/)?\s*$")
IS_COMMENT = re.compile(r"^\s*(//|/\*|\*|#(?![\[!]))")


def words(text):
    """Lower-case words, with camelCase and snake_case names split apart."""
    spaced = re.sub(r"([a-z0-9])([A-Z])", r"\1 \2", text)
    return [w.lower() for w in re.findall(r"[A-Za-z]{2,}", spaced)]


def same(a, b):
    stem = min(len(a), len(b), 5)
    return stem >= 3 and a[:stem] == b[:stem]


def restates(comment, code):
    said = [w for w in words(comment) if w not in FILLER]
    named = words(code)
    return bool(said) and all(any(same(w, n) for n in named) for w in said)


def findings(path):
    with open(path, encoding="utf-8") as source:
        lines = source.read().split("\n")
    for i, line in enumerate(lines[:-1]):
        alone = not (i and IS_COMMENT.match(lines[i - 1])) and not IS_COMMENT.match(lines[i + 1])
        if IS_COMMENT.match(line) and alone and lines[i + 1].strip():
            if restates(COMMENT.match(line).group(1), lines[i + 1]):
                yield f"{path}:{i + 1}: {line.strip()}"


def main():
    tracked = subprocess.run(
        ["git", "ls-files", "*.rs", "*.kt", "*.kts", "*.swift", "*.sh"],
        check=True, capture_output=True, text=True,
    ).stdout.split()
    found = [finding for path in tracked for finding in findings(path)]
    if found:
        print("comments: this repeats the code under it; say why, or delete it", file=sys.stderr)
        for finding in found:
            print(f"    {finding}", file=sys.stderr)
        sys.exit(1)


main()
