#!/usr/bin/env bash
# Verify error and boundary behavior on a ClickHouse 26.8+ server with the UDFs deployed.
# Usage: bash tests/test_errors.sh [extra clickhouse client args...]
set -euo pipefail

# Forward extra client args (like --host) to every invocation.
if [[ -n "${CH_CLIENT:-}" ]]; then
    read -r -a CLIENT_BIN <<< "$CH_CLIENT"
else
    CLIENT_BIN=(clickhouse client)
fi
CLIENT_CMD=("${CLIENT_BIN[@]}" "$@")

check_error() {
    local sql="$1"
    local expected_text="$2"
    local output
    if output=$("${CLIENT_CMD[@]}" -q "$sql" 2>&1); then
        echo "FAIL: expected WASM_ERROR but query succeeded: $sql" >&2
        exit 1
    fi
    if [[ "$output" != *"WASM_ERROR"* || "$output" != *"$expected_text"* ]]; then
        echo "FAIL: unexpected error for: $sql" >&2
        echo "$output" >&2
        exit 1
    fi
    echo "PASS: $sql"
}

check_value() {
    local sql="$1"
    local expected="$2"
    local output
    if ! output=$("${CLIENT_CMD[@]}" -q "$sql" 2>&1); then
        echo "FAIL: unexpected error for: $sql" >&2
        echo "$output" >&2
        exit 1
    fi
    if [[ "$output" != "$expected" ]]; then
        echo "FAIL: unexpected result for: $sql" >&2
        echo "got:      $output" >&2
        echo "expected: $expected" >&2
        exit 1
    fi
    echo "PASS: $sql"
}

check_value "SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lY年%lM%lD')" ""
check_value "SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%%throw')" ""
check_value "SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lbD/%throw//')" ""
check_value "SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY%throw')" "二〇二五"
check_value "SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%%throw')" "%throw"

check_error "SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lM%throw')" "2101-01-01 (Date32 day 47847)"
check_error "SELECT formatChineseLunarDate(toDate32('1900-12-31'), '%throw')" "1900-12-31 (Date32 day -25203)"
check_error "SELECT toChineseLunarDate(toDate32('2101-01-01'))" "WASM_ERROR"
check_error "SELECT fromChineseLunarDate(toUInt16(2025), toUInt8(2), toUInt8(1), true)" "WASM_ERROR"
