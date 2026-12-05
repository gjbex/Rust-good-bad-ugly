#!/usr/bin/env bash

set -euo pipefail

for tool in cargo hyperfine; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'error: %s is required but was not found in PATH\n' "$tool" >&2
        exit 1
    fi
done

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/naive"
build_dir=$(mktemp -d "${TMPDIR:-/tmp}/heat-diffusion-builds.XXXXXXXX")
trap 'rm -rf -- "$build_dir"' EXIT

printf 'Fetching locked dependencies before timing\n'
cargo fetch --locked

printf '\nBuilding with the dev profile (debug)\n'
time -p cargo build --locked --offline --target-dir "$build_dir"

printf '\nBuilding with the release profile\n'
time -p cargo build --release --locked --offline --target-dir "$build_dir"

cd -- "$build_dir"
simulation_args=(--grid-size 100 --steps 500)
debug_output=$(./debug/heat-diffusion "${simulation_args[@]}" --show)
release_output=$(./release/heat-diffusion "${simulation_args[@]}" --show)

if [[ "$debug_output" != "$release_output" ]]; then
    printf 'error: the debug and release simulation outputs differ\n' >&2
    exit 1
fi

printf '\nBoth profiles reported the same step count and printed grid.\n'
printf 'Timing the executables with %s\n' "${simulation_args[*]}"
hyperfine --shell=none --warmup 1 --runs 5 \
    "./debug/heat-diffusion ${simulation_args[*]}" \
    "./release/heat-diffusion ${simulation_args[*]}"
