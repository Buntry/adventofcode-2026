#!/usr/bin/env bash
# Download your puzzle input. Needs your adventofcode.com session cookie in
# AOC_SESSION (env var or a .env file at the repo root). AoC asks automated
# clients to set a User-Agent with contact info: set AOC_USER_AGENT for that.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ -f .env ]] && source .env
day="${1:?usage: scripts/fetch.sh DAY [YEAR]}"
year="${2:-2026}"
: "${AOC_SESSION:?set AOC_SESSION (browser cookie named 'session')}"
out="inputs/day$(printf %02d "$day").txt"
curl -fsS --cookie "session=$AOC_SESSION" \
  -A "${AOC_USER_AGENT:-aoc-input-fetcher (curl)}" \
  "https://adventofcode.com/$year/day/$day/input" -o "$out"
echo "wrote $out"
