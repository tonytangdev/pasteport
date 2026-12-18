#!/bin/sh
# The repository is public. Fails when a tracked file holds a tailnet address
# or name other than the example ones, which is how a real device leaks in.
#
# Examples that are allowed: any address in 100.64.0.x, the last address of
# the Tailscale range (100.127.255.255), and names under tail1234.ts.net.
set -eu

tailnet_address='100\.(6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.[0-9]{1,3}\.[0-9]{1,3}'
tailnet_name='[A-Za-z0-9-]+\.ts\.net'
allowed='100\.64\.0\.[0-9]{1,3}|100\.127\.255\.255|tail1234\.ts\.net'

found=$(git grep -nIoE "$tailnet_address|$tailnet_name" -- . ':!scripts/check-privacy.sh' | grep -vE ":($allowed)\$" || true)
if [ -n "$found" ]; then
    echo "These look like real tailnet addresses or names. Use the example values (see AGENTS.md):" >&2
    echo "$found" >&2
    exit 1
fi
