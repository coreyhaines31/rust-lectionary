#!/bin/sh
# Smoke-tests a built lectionary binary: known dates, JSON, a month, --help, and bad input.
#   sh tools/smoke.sh target/release/lectionary
set -eu
bin=${1:-target/release/lectionary}

fail() {
    echo "smoke: $*" >&2
    exit 1
}

# Runs the binary and requires the exit status $1 (the rest are its arguments).
expect_status() {
    want=$1
    shift
    set +e
    "$bin" "$@" >/dev/null 2>&1
    got=$?
    set -e
    [ "$got" -eq "$want" ] || fail "'$bin $*' exited $got, expected $want"
}

out=$("$bin" 2026-12-25)
echo "$out" | grep -q '^2026-12-25  Nativity of Christ$' || fail "Christmas header: $out"
echo "$out" | grep -q 'First Lesson:   \*Isaiah 9:1-7$' || fail "Christmas first lesson: $out"

json=$("$bin" --json 2026-01-06)
echo "$json" | grep -q '"holy_day":"Epiphany"' || fail "Epiphany JSON: $json"
echo "$json" | grep -q '"reference":"Isaiah 60"' || fail "Epiphany JSON: $json"

"$bin" 2026-01-01 | grep -q 'Genesis 17:9-end' || fail "January 1"
"$bin" 2028-02-29 | grep -q 'Second Lesson:  Matthew 7$' || fail "February 29"

days=$("$bin" --month 2026-12 | grep -c '^2026-12-')
[ "$days" -eq 31 ] || fail "December lists $days days"
days=$("$bin" --month 2026-02 | grep -c '^2026-02-')
[ "$days" -eq 28 ] || fail "February 2026 lists $days days"

"$bin" --help | grep -q 'Usage: lectionary' || fail "--help"
expect_status 0 --help
expect_status 0 2026-12-25
expect_status 2 2026-02-29
expect_status 2 2026-13-01
expect_status 2 not-a-date
expect_status 2 --month 2026-1
expect_status 2
expect_status 2 --bogus

echo "smoke: ok"
