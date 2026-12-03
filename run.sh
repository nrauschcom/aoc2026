#!/usr/bin/env bash
# Usage: ./run.sh <day> [runs]
#   ./run.sh 1        -> day01, 1000 timed runs
#   ./run.sh 01 5000  -> day01, 5000 timed runs
#
# Builds dayXX with the "timing" profile (release optimizations + util::time() enabled),
# runs it once with output on inputs/dayXX.txt, then runs it [runs] times silently and
# prints avg / std / min / max of every util::time() label and of the whole process.

# Disclaimer: This test script was created with AI assistance, not part of the actual AoC solutions

set -euo pipefail

cd "$(dirname "$0")"

if [[ $# -lt 1 ]]; then
    echo "Usage: $0 <day> [runs]" >&2
    exit 1
fi

day=$(printf "day%02d" "$((10#$1))")
runs=${2:-1000}
input="inputs/$day.txt"
bin="target/timing/$day"

[[ -f "$input" ]] || { echo "Input file not found: $input" >&2; exit 1; }

cargo build --profile timing -q -p "$day"

echo "== $day output"
"$bin" < "$input"

echo
echo "== timing $runs runs"
times=()
labels=$(mktemp)
trap 'rm -f "$labels"' EXIT
for ((i = 0; i < runs; i++)); do
    # EPOCHREALTIME is "seconds.micros" (decimal separator depends on locale),
    # removing the separator gives integer microseconds
    t0=${EPOCHREALTIME/[.,]/}
    "$bin" < "$input" > /dev/null 2>> "$labels"
    t1=${EPOCHREALTIME/[.,]/}
    times+=($((t1 - t0)))
done

# util::time() lines look like "[solve] 39.441µs (+29.741µs)".
# Stats use the first value (time since util::start()), converted to µs.
{
    grep -a '^\[' "$labels" | awk '{ print $1, $2 }'
    printf '[process] %sµs\n' "${times[@]}"
} | awk '
function to_us(v) {
    if (v ~ /ns$/) return v / 1000
    if (v ~ /µs$/) return v + 0
    if (v ~ /ms$/) return v * 1000
    if (v ~ /s$/)  return v * 1000000
    return v + 0
}
{
    l = $1; d = to_us($2)
    if (!(l in n)) order[++k] = l
    n[l]++; sum[l] += d; sumsq[l] += d * d
    if (n[l] == 1 || d < min[l]) min[l] = d
    if (n[l] == 1 || d > max[l]) max[l] = d
}
END {
    printf "%-12s %12s %12s %12s %12s\n", "label", "avg µs", "std µs", "min µs", "max µs"
    for (i = 1; i <= k; i++) {
        l = order[i]; avg = sum[l] / n[l]
        var = sumsq[l] / n[l] - avg * avg; if (var < 0) var = 0
        printf "%-12s %12.2f %12.2f %12.2f %12.2f\n", l, avg, sqrt(var), min[l], max[l]
    }
}'
