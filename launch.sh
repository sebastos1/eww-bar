#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "build"
cd niri-eww && cargo build --release
cd ..

eww -c . daemon

outputs=$(./niri-eww/target/release/niri-eww-outputs)
echo "outputs: $outputs"

echo "$outputs" | jq -r '.[]' | while read -r output; do
    echo "bar with output: $output"
    eww -c . open bar --id "bar-${output}" --arg "output=$output"
done
