#!/bin/sh
# Builds Second Reality when needed and starts it. Options go to the program,
# for example: ./play.sh --part 5
set -e
cd "$(dirname "$0")"
cargo build --release --quiet
exec target/release/second-reality "$@"
