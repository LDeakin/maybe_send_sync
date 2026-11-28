#!/usr/bin/env bash
# Usage: ci/probe.sh <target> <features> <send|not_send> [rustflags]
#
# Checks that maybe_send_sync selects the expected mode: the probe must compile with
# `assert_<expected>` and fail with E0277 (a Send/Sync error) with `assert_<opposite>`.
set -euo pipefail

target=$1
features=$2
expected=$3
rustflags=${4:-}

case $expected in
send) opposite=not_send ;;
not_send) opposite=send ;;
*)
    echo "expected must be send or not_send, got '$expected'" >&2
    exit 2
    ;;
esac

export RUSTFLAGS="-D warnings $rustflags"
# A separate target dir per rustflags avoids rebuilding the probe's dependencies between rows.
export CARGO_TARGET_DIR="target/probe/$target${rustflags:+-$(printf %s "$rustflags" | tr -c 'A-Za-z0-9' _)}"

check() {
    cargo check -p probe --target "$target" --features "$features async_trait assert_$1"
}

echo "::group::$target [$features] $rustflags: expect assert_$expected to pass"
check "$expected"
echo "::endgroup::"

echo "::group::$target [$features] $rustflags: expect assert_$opposite to fail with E0277"
status=0
output=$(check "$opposite" 2>&1) || status=$?
echo "$output"
echo "::endgroup::"
if [ "$status" -eq 0 ]; then
    echo "::error::assert_$opposite compiled on $target [$features] $rustflags; expected $expected"
    exit 1
fi
if ! grep -q 'E0277' <<<"$output" ||
   ! grep -Eq 'cannot be sent|shared between threads|the trait `(Send|Sync)` is not implemented' <<<"$output"; then
    echo "::error::assert_$opposite failed on $target [$features] $rustflags for a reason other than a Send/Sync bound"
    exit 1
fi
echo "ok: $target [$features] $rustflags is $expected"
