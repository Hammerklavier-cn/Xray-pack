#!/usr/bin/env sh
set -eu

cargo clippy --locked --profile dev-rel --all-targets -- -D warnings
