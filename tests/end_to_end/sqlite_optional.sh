#!/usr/bin/env bash
# Verify NDJSON SDK deployment without a plugin or system SQLite on glibc Linux.
set -euo pipefail
repo_dir=$(cd "$(dirname "$0")/../.." && pwd)
cd "$repo_dir"
test_dir=$(mktemp -d)
trap 'rm -rf "$test_dir"' EXIT
cargo build --release --features sqlite -p actrail-kv-sdk-receiver -p actrail-kv-sdk-analyzer -p actrail-kv-sdk-reporter -p actrail-kv-storage-sqlite
library_dir=$(realpath "${CARGO_TARGET_DIR:-target}/release")
cc -shared -fPIC -Wall -Wextra -Werror tests/fixtures/storage/deny_sqlite.c -o "$test_dir/deny_sqlite.so"
for component in receiver analyzer reporter; do
    if readelf -d "$library_dir/libactrail_${component}.so" | grep -q libsqlite3; then
        echo "FAIL: SDK $component directly links SQLite" >&2
        exit 1
    fi
done
readelf -d "$library_dir/libactrail_kv_storage_sqlite.so" | grep libsqlite3
LD_AUDIT="$test_dir/deny_sqlite.so" ACTRAIL_SQLITE_PLUGIN="$test_dir/missing.so" \
    python3 tests/fixtures/storage/optional_sdk.py "$library_dir"
env -u ACTRAIL_SQLITE_PLUGIN LD_AUDIT="$test_dir/deny_sqlite.so" \
    python3 tests/fixtures/storage/optional_sdk.py "$library_dir"
